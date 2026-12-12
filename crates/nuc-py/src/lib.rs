//! Python bindings for `nucrec` (Python package `nucrec`).
//!
//! The bindings are thin: each function converts Python values to core types, calls the Rust
//! library and converts the result back. Physics is tested in the Rust crates; the Python tests
//! (`crates/nuc-py/tests`) check the conversions and error mapping. Values are plain floats with
//! the unit in the argument or key name (ADR 0002).

use nuc_core::{CoreError, Energy, Model, ModelInfo, Nuclide, Parity, Particle, Spin, Uncertain};
use nuc_ld::{ConstantTemperature, LevelDensity};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyDict;

#[allow(clippy::needless_pass_by_value)] // used as a `map_err` callback, which passes the error by value
fn value_error(e: CoreError) -> PyErr {
    PyValueError::new_err(e.to_string())
}

/// A nuclide: atomic number Z, mass number A and isomer number.
#[pyclass(name = "Nuclide", module = "nucrec", frozen, eq, hash, ord)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct PyNuclide(Nuclide);

#[pymethods]
impl PyNuclide {
    /// Nuclide from a name such as "Fe56", "56Fe", "Fe-56" or "Am242m".
    #[new]
    fn new(name: &str) -> PyResult<Self> {
        name.parse().map(Self).map_err(value_error)
    }

    /// Nuclide from Z, A and the isomer number (0 = ground state).
    #[staticmethod]
    #[pyo3(signature = (z, a, isomer = 0))]
    fn from_za(z: u32, a: u32, isomer: u32) -> PyResult<Self> {
        Nuclide::new(z, a)
            .and_then(|n| n.with_isomer(isomer))
            .map(Self)
            .map_err(value_error)
    }

    /// Atomic number.
    #[getter]
    fn z(&self) -> u32 {
        self.0.z()
    }

    /// Neutron number.
    #[getter]
    fn n(&self) -> u32 {
        self.0.n()
    }

    /// Mass number.
    #[getter]
    fn a(&self) -> u32 {
        self.0.a()
    }

    /// Isomer number (0 = ground state).
    #[getter]
    fn isomer(&self) -> u32 {
        self.0.isomer()
    }

    /// 1000·Z + A.
    #[getter]
    fn za(&self) -> u32 {
        self.0.za()
    }

    /// Element symbol.
    #[getter]
    fn symbol(&self) -> &'static str {
        self.0.symbol()
    }

    fn __str__(&self) -> String {
        self.0.to_string()
    }

    fn __repr__(&self) -> String {
        format!("Nuclide('{}')", self.0)
    }
}

/// The light particles (projectiles and ejectiles), as a list of dicts.
#[pyfunction]
fn particles(py: Python<'_>) -> PyResult<Vec<Bound<'_, PyDict>>> {
    Particle::ALL
        .iter()
        .map(|p| {
            let d = PyDict::new(py);
            d.set_item("symbol", p.symbol())?;
            d.set_item("z", p.z())?;
            d.set_item("a", p.a())?;
            d.set_item("spin", p.spin().as_f64())?;
            d.set_item("parity", p.parity().sign())?;
            d.set_item("mass_mev", p.mass().as_mev())?;
            Ok(d)
        })
        .collect()
}

/// The physical constants used (CODATA 2022), as a list of dicts.
#[pyfunction]
fn constants(py: Python<'_>) -> PyResult<Vec<Bound<'_, PyDict>>> {
    nuc_core::constants::TABLE
        .iter()
        .map(|c| {
            let d = PyDict::new(py);
            d.set_item("name", c.name)?;
            d.set_item("value", c.value)?;
            d.set_item("uncertainty", c.uncertainty)?;
            d.set_item("unit", c.unit)?;
            Ok(d)
        })
        .collect()
}

fn model_dict<'py>(py: Python<'py>, m: &ModelInfo) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("kind", m.kind.as_str())?;
    d.set_item("id", m.id)?;
    d.set_item("name", m.name)?;
    d.set_item("reference", m.reference)?;
    let params = m
        .parameters
        .iter()
        .map(|p| {
            let pd = PyDict::new(py);
            pd.set_item("name", p.name)?;
            pd.set_item("unit", p.unit)?;
            pd.set_item("description", p.description)?;
            Ok(pd)
        })
        .collect::<PyResult<Vec<_>>>()?;
    d.set_item("parameters", params)?;
    Ok(d)
}

/// The available physics models and their parameters, as a list of dicts.
#[pyfunction]
fn models(py: Python<'_>) -> PyResult<Vec<Bound<'_, PyDict>>> {
    nuc_ld::MODELS.iter().map(|m| model_dict(py, m)).collect()
}

/// Value and standard uncertainty from a float or a (value, std_dev) pair.
#[derive(FromPyObject)]
enum UncertainArg {
    Pair(f64, f64),
    Value(f64),
}

impl UncertainArg {
    fn into_uncertain(self) -> Result<Uncertain, CoreError> {
        match self {
            Self::Pair(v, s) => Uncertain::new(v, s),
            Self::Value(v) => Uncertain::exact(v),
        }
    }
}

/// Constant-temperature level density (Gilbert and Cameron 1965).
///
/// Each parameter is a float or a (value, std_dev) pair. `temperature_mev` and `e0_mev` are in
/// MeV; `sigma2` is dimensionless. Densities are in 1/MeV.
#[pyclass(name = "ConstantTemperature", module = "nucrec", frozen)]
struct PyConstantTemperature(ConstantTemperature);

#[pymethods]
impl PyConstantTemperature {
    #[new]
    fn new(
        nuclide: &PyNuclide,
        temperature_mev: UncertainArg,
        e0_mev: UncertainArg,
        sigma2: UncertainArg,
    ) -> PyResult<Self> {
        let build = || {
            ConstantTemperature::new(
                nuclide.0,
                temperature_mev.into_uncertain()?,
                e0_mev.into_uncertain()?,
                sigma2.into_uncertain()?,
            )
        };
        build().map(Self).map_err(value_error)
    }

    /// The nuclide.
    #[getter]
    fn nuclide(&self) -> PyNuclide {
        PyNuclide(self.0.nuclide())
    }

    /// Model metadata, as in `models()`.
    #[getter]
    fn info<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        model_dict(py, self.0.info())
    }

    /// Parameters as a dict: name -> (value, std_dev, unit, source).
    #[getter]
    fn parameters<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let d = PyDict::new(py);
        for p in self.0.parameters() {
            let item = (p.value.value(), p.value.std_dev(), &p.unit, &p.source);
            d.set_item(&p.name, item)?;
        }
        Ok(d)
    }

    /// Total level density ρ(Ex) in 1/MeV.
    fn total(&self, ex_mev: f64) -> f64 {
        self.0.total(Energy::mev(ex_mev))
    }

    /// Level density ρ(Ex, J, π) in 1/MeV; `parity` is +1 or -1.
    fn spin_parity(&self, ex_mev: f64, j: f64, parity: i32) -> PyResult<f64> {
        let j = Spin::from_f64(j).map_err(value_error)?;
        let parity = match parity {
            1 => Parity::Plus,
            -1 => Parity::Minus,
            _ => return Err(PyValueError::new_err("parity must be +1 or -1")),
        };
        Ok(self.0.spin_parity(Energy::mev(ex_mev), j, parity))
    }
}

/// Native part of the `nucrec` package.
#[pymodule]
fn _nucrec(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add_class::<PyNuclide>()?;
    m.add_class::<PyConstantTemperature>()?;
    m.add_function(wrap_pyfunction!(particles, m)?)?;
    m.add_function(wrap_pyfunction!(constants, m)?)?;
    m.add_function(wrap_pyfunction!(models, m)?)?;
    Ok(())
}
