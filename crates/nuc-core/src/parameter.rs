//! Values with uncertainties, and named model parameters.
//!
//! Every model parameter in `nucrec` is a [`Parameter`]: a value, its standard uncertainty, its
//! unit and where it came from. This makes uncertainty quantification possible without changing
//! model code later.

use crate::error::CoreError;
use serde::{Deserialize, Serialize};
use std::fmt;

/// A value with a standard uncertainty (one standard deviation).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "UncertainRepr")]
pub struct Uncertain {
    value: f64,
    std_dev: f64,
}

/// Serialized form of [`Uncertain`], validated on input.
#[derive(Deserialize)]
struct UncertainRepr {
    value: f64,
    std_dev: f64,
}

impl TryFrom<UncertainRepr> for Uncertain {
    type Error = CoreError;
    fn try_from(r: UncertainRepr) -> Result<Self, Self::Error> {
        Uncertain::new(r.value, r.std_dev)
    }
}

impl Uncertain {
    /// A value with a standard uncertainty.
    ///
    /// # Errors
    /// [`CoreError::InvalidUncertainty`] if a number is not finite or `std_dev` < 0.
    pub fn new(value: f64, std_dev: f64) -> Result<Self, CoreError> {
        if value.is_finite() && std_dev.is_finite() && std_dev >= 0.0 {
            Ok(Self { value, std_dev })
        } else {
            Err(CoreError::InvalidUncertainty { value, std_dev })
        }
    }

    /// A value with a relative standard uncertainty (e.g. 0.05 for 5 %).
    ///
    /// # Errors
    /// [`CoreError::InvalidUncertainty`] if the result is not valid.
    pub fn with_relative(value: f64, relative: f64) -> Result<Self, CoreError> {
        Self::new(value, (value * relative).abs())
    }

    /// An exact value (zero uncertainty).
    ///
    /// # Errors
    /// [`CoreError::InvalidUncertainty`] if the value is not finite.
    pub fn exact(value: f64) -> Result<Self, CoreError> {
        Self::new(value, 0.0)
    }

    /// Central value.
    pub const fn value(self) -> f64 {
        self.value
    }

    /// Standard uncertainty.
    pub const fn std_dev(self) -> f64 {
        self.std_dev
    }

    /// Variance, σ².
    pub fn variance(self) -> f64 {
        self.std_dev * self.std_dev
    }

    /// Relative uncertainty σ/|x|, or `None` if the value is zero.
    pub fn relative(self) -> Option<f64> {
        (self.value != 0.0).then(|| self.std_dev / self.value.abs())
    }

    /// True if the uncertainty is zero.
    pub fn is_exact(self) -> bool {
        self.std_dev == 0.0
    }
}

impl fmt::Display for Uncertain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(p) = f.precision() {
            write!(f, "{:.*} ± {:.*}", p, self.value, p, self.std_dev)
        } else {
            write!(f, "{} ± {}", self.value, self.std_dev)
        }
    }
}

/// A named model parameter with uncertainty, unit and source.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Parameter {
    /// Machine name, e.g. `"kd03.v1"`.
    pub name: String,
    /// Value and standard uncertainty.
    pub value: Uncertain,
    /// Unit as text, e.g. `"MeV"`, `"fm"`, or `""` for dimensionless.
    pub unit: String,
    /// Where the value came from: a reference, data set or fit.
    pub source: String,
}

impl Parameter {
    /// A new parameter.
    pub fn new(
        name: impl Into<String>,
        value: Uncertain,
        unit: impl Into<String>,
        source: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            value,
            unit: unit.into(),
            source: source.into(),
        }
    }
}

impl fmt::Display for Parameter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} = {}", self.name, self.value)?;
        if !self.unit.is_empty() {
            write!(f, " {}", self.unit)?;
        }
        write!(f, " [{}]", self.source)
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // exact values (stored constants, exact unit factors) are compared exactly
mod tests {
    use super::*;

    #[test]
    fn construction() {
        let u = Uncertain::new(2.0, 0.1).unwrap();
        assert_eq!((u.value(), u.std_dev()), (2.0, 0.1));
        assert!((u.variance() - 0.01).abs() < 1.0e-15);
        assert!((u.relative().unwrap() - 0.05).abs() < 1.0e-15);
        assert!(!u.is_exact());

        let e = Uncertain::exact(3.0).unwrap();
        assert!(e.is_exact());
        assert_eq!(e.relative(), Some(0.0));

        let r = Uncertain::with_relative(-4.0, 0.25).unwrap();
        assert_eq!((r.value(), r.std_dev()), (-4.0, 1.0));
        assert_eq!(r.relative(), Some(0.25));

        assert_eq!(Uncertain::new(0.0, 1.0).unwrap().relative(), None);
    }

    #[test]
    fn invalid_values() {
        for (v, s) in [
            (f64::NAN, 0.0),
            (f64::INFINITY, 0.0),
            (1.0, -0.1),
            (1.0, f64::NAN),
            (1.0, f64::INFINITY),
        ] {
            assert!(Uncertain::new(v, s).is_err(), "{v} {s}");
        }
        assert!(Uncertain::exact(f64::NAN).is_err());
        assert!(Uncertain::with_relative(1.0, f64::NAN).is_err());
    }

    #[test]
    fn display() {
        let u = Uncertain::new(1.5, 0.26).unwrap();
        assert_eq!(u.to_string(), "1.5 ± 0.26");
        assert_eq!(format!("{u:.1}"), "1.5 ± 0.3");

        let p = Parameter::new("rv", Uncertain::new(1.2, 0.02).unwrap(), "fm", "test");
        assert_eq!(p.to_string(), "rv = 1.2 ± 0.02 fm [test]");
        let q = Parameter::new("ratio", Uncertain::exact(1.0).unwrap(), "", "def");
        assert_eq!(q.to_string(), "ratio = 1 ± 0 [def]");
    }

    /// A formatter target that fails after `ok` successful writes.
    struct FailAfter {
        ok: usize,
    }
    impl std::fmt::Write for FailAfter {
        fn write_str(&mut self, _: &str) -> std::fmt::Result {
            if self.ok == 0 {
                return Err(std::fmt::Error);
            }
            self.ok -= 1;
            Ok(())
        }
    }

    #[test]
    fn display_propagates_formatter_errors() {
        use std::fmt::Write as _;
        let p = Parameter::new("rv", Uncertain::new(1.2, 0.02).unwrap(), "fm", "test");
        // Fail at each write in turn: every `?` in `Display` must pass the error on.
        for ok in 0..8 {
            assert!(write!(FailAfter { ok }, "{p}").is_err(), "ok = {ok}");
        }
        assert!(write!(FailAfter { ok: 100 }, "{p}").is_ok());
    }

    #[test]
    fn serde_validates_input() {
        let p = Parameter::new("a", Uncertain::new(8.0, 0.5).unwrap(), "MeV^-1", "x");
        let json = serde_json::to_string(&p).unwrap();
        assert_eq!(serde_json::from_str::<Parameter>(&json).unwrap(), p);

        let bad = r#"{"value": 1.0, "std_dev": -1.0}"#;
        assert!(serde_json::from_str::<Uncertain>(bad).is_err());
    }
}
