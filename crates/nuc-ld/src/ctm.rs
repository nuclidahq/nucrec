//! Constant-temperature model.

use crate::{LevelDensity, spin_distribution};
use nuc_core::{
    CoreError, Energy, Model, ModelInfo, ModelKind, Nuclide, Parameter, ParameterSet,
    ParameterSpec, Parity, Spin, Uncertain,
};

const ID: &str = "ctm";

pub(crate) static INFO: ModelInfo = ModelInfo {
    kind: ModelKind::LevelDensity,
    id: ID,
    name: "Constant-temperature model",
    reference: "A. Gilbert and A. G. W. Cameron, Can. J. Phys. 43 (1965) 1446",
    parameters: &[
        ParameterSpec {
            name: "T",
            unit: "MeV",
            description: "nuclear temperature",
        },
        ParameterSpec {
            name: "E0",
            unit: "MeV",
            description: "energy shift",
        },
        ParameterSpec {
            name: "sigma2",
            unit: "",
            description: "spin cut-off parameter squared",
        },
    ],
};

/// Constant-temperature level density (Gilbert and Cameron 1965):
///
/// ρ(Ex) = (1/T) · exp((Ex − E0) / T)  for Ex ≥ 0, and 0 below,
///
/// ρ(Ex, J, π) = ½ · R(J) · ρ(Ex), with R the [`spin_distribution`] and equal parities.
///
/// The cumulative number of levels is N(Ex) = exp((Ex − E0)/T) − exp(−E0/T), and the
/// temperature is T = (d ln ρ / dEx)⁻¹. In this phase σ² does not depend on energy.
/// Parameter values are central values; uncertainties are used by sampling (ADR 0007).
#[derive(Debug, Clone, PartialEq)]
pub struct ConstantTemperature {
    nuclide: Nuclide,
    parameters: ParameterSet,
    t: f64,
    e0: f64,
    sigma2: f64,
}

impl ConstantTemperature {
    /// A model from a full parameter set with the names and units in its [`ModelInfo`]
    /// (`T` and `E0` in MeV, `sigma2` dimensionless).
    ///
    /// # Errors
    /// The errors of [`ModelInfo::check`], and [`CoreError::InvalidParameter`] if T ≤ 0 or σ² ≤ 0.
    pub fn from_parameters(nuclide: Nuclide, parameters: ParameterSet) -> Result<Self, CoreError> {
        INFO.check(&parameters)?;
        // `check` has confirmed that every parameter is present.
        let value = |name: &str| parameters.get(name).map_or(0.0, |p| p.value.value());
        let (t, e0, sigma2) = (value("T"), value("E0"), value("sigma2"));
        for (name, v) in [("T", t), ("sigma2", sigma2)] {
            if v <= 0.0 {
                return Err(CoreError::InvalidParameter {
                    model: ID,
                    name,
                    value: v,
                    reason: "must be > 0",
                });
            }
        }
        Ok(Self {
            nuclide,
            parameters,
            t,
            e0,
            sigma2,
        })
    }

    /// A model from values given by the user, in MeV for `t` and `e0`.
    ///
    /// # Errors
    /// As [`ConstantTemperature::from_parameters`].
    pub fn new(
        nuclide: Nuclide,
        t: Uncertain,
        e0: Uncertain,
        sigma2: Uncertain,
    ) -> Result<Self, CoreError> {
        let source = "user input";
        ParameterSet::new(vec![
            Parameter::new("T", t, "MeV", source),
            Parameter::new("E0", e0, "MeV", source),
            Parameter::new("sigma2", sigma2, "", source),
        ])
        .and_then(|set| Self::from_parameters(nuclide, set))
    }
}

impl Model for ConstantTemperature {
    fn info(&self) -> &'static ModelInfo {
        &INFO
    }

    fn parameters(&self) -> &ParameterSet {
        &self.parameters
    }
}

impl LevelDensity for ConstantTemperature {
    fn nuclide(&self) -> Nuclide {
        self.nuclide
    }

    fn total(&self, ex: Energy) -> f64 {
        let ex = ex.as_mev();
        if ex < 0.0 {
            0.0
        } else {
            ((ex - self.e0) / self.t).exp() / self.t
        }
    }

    fn spin_parity(&self, ex: Energy, j: Spin, _parity: Parity) -> f64 {
        let odd_a = self.nuclide.a() % 2 == 1;
        if j.is_half_integer() != odd_a {
            return 0.0;
        }
        0.5 * spin_distribution(j, self.sigma2) * self.total(ex)
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // stored parameter values are compared exactly
mod tests {
    use super::*;
    use crate::contract;

    fn exact(v: f64) -> Uncertain {
        Uncertain::exact(v).unwrap()
    }

    fn fe56() -> ConstantTemperature {
        // Typical values for ⁵⁶Fe (of the order found by Gilbert and Cameron 1965);
        // the tests below check laws that hold for any valid values.
        ConstantTemperature::new(
            Nuclide::new(26, 56).unwrap(),
            Uncertain::new(1.3, 0.05).unwrap(),
            exact(0.4),
            exact(9.0),
        )
        .unwrap()
    }

    fn energies() -> Vec<Energy> {
        (0..=40).map(|i| Energy::mev(0.25 * f64::from(i))).collect()
    }

    #[test]
    fn passes_the_contract_for_even_and_odd_a() {
        contract::check(&fe56(), &energies(), 1.0e-2);
        let fe57 = ConstantTemperature::new(
            Nuclide::new(26, 57).unwrap(),
            exact(1.2),
            exact(-0.8),
            exact(12.0),
        )
        .unwrap();
        contract::check(&fe57, &energies(), 1.0e-2);
    }

    #[test]
    fn metadata_and_parameters() {
        let m = fe56();
        assert_eq!(m.info().id, "ctm");
        assert_eq!(m.nuclide(), Nuclide::new(26, 56).unwrap());
        let t = m.parameters().get("T").unwrap();
        assert_eq!(t.value.value(), 1.3);
        assert_eq!(t.value.std_dev(), 0.05);
        assert_eq!(t.unit, "MeV");
        assert_eq!(t.source, "user input");
        assert_eq!(m.parameters().len(), 3);
    }

    /// Definition of the nuclear temperature: 1/T = d ln ρ / dEx (Gilbert and Cameron
    /// 1965). Central difference with h = 1 keV; its error is about h²/(6T²) ≈ 10⁻⁷.
    #[test]
    fn log_derivative_is_inverse_temperature() {
        let m = fe56();
        let h = 1.0e-3;
        for ex in [0.5, 2.0, 5.0, 8.0] {
            let up = m.total(Energy::mev(ex + h)).ln();
            let down = m.total(Energy::mev(ex - h)).ln();
            let inv_t = (up - down) / (2.0 * h);
            assert!((inv_t - 1.0 / 1.3).abs() < 1.0e-6, "{ex}: {inv_t}");
        }
    }

    /// The cumulative number of levels of the CTM is N(Ex) = exp((Ex − E0)/T) + const
    /// (Gilbert and Cameron 1965); with N(0) = 0 the constant is −exp(−E0/T).
    /// The integral of ρ is done here with Simpson's rule (2000 intervals, relative error
    /// < 10⁻¹⁰ for this smooth function).
    #[test]
    fn integral_is_the_counting_function() {
        let m = fe56();
        let (temperature, shift): (f64, f64) = (1.3, 0.4);
        for ex in [1.0_f64, 3.0, 6.0] {
            let n = 2000;
            let h = ex / f64::from(n);
            let simpson: f64 = (0..=n)
                .map(|i| {
                    let w = if i == 0 || i == n {
                        1.0
                    } else if i % 2 == 1 {
                        4.0
                    } else {
                        2.0
                    };
                    w * m.total(Energy::mev(h * f64::from(i)))
                })
                .sum::<f64>()
                * h
                / 3.0;
            let counting = ((ex - shift) / temperature).exp() - (-shift / temperature).exp();
            assert!((simpson / counting - 1.0).abs() < 1.0e-10, "{ex}");
        }
    }

    /// Below the ground state there are no levels.
    #[test]
    fn zero_below_ground_state() {
        let m = fe56();
        assert_eq!(m.total(Energy::mev(-0.1)), 0.0);
        assert_eq!(
            m.spin_parity(Energy::mev(-0.1), Spin::integer(2), Parity::Plus),
            0.0
        );
        assert!(m.total(Energy::ZERO) > 0.0);
    }

    /// Parity equipartition and the spin selection by mass number (even A: integer J).
    #[test]
    fn parity_and_spin_kind() {
        let m = fe56();
        let ex = Energy::mev(5.0);
        let plus = m.spin_parity(ex, Spin::integer(3), Parity::Plus);
        let minus = m.spin_parity(ex, Spin::integer(3), Parity::Minus);
        assert!(plus > 0.0);
        assert_eq!(plus, minus);
        assert_eq!(m.spin_parity(ex, Spin::from_two_j(5), Parity::Plus), 0.0);
    }

    /// Sum over J and π for even A: Σ R(J) = 1 + 1/(24σ²) (see `spin_dist` tests), so
    /// Σ ρ(J,π) / ρ = 1 + 1/(24·9) = 1.00463 to O(σ⁻⁴) ≈ 5·10⁻⁵.
    #[test]
    fn spin_parity_sum_rule() {
        let m = fe56();
        let ex = Energy::mev(4.0);
        let sum: f64 = (0..200)
            .flat_map(|j| [Parity::Plus, Parity::Minus].map(|p| (j, p)))
            .map(|(j, p)| m.spin_parity(ex, Spin::integer(j), p))
            .sum();
        let ratio = sum / m.total(ex);
        assert!((ratio - (1.0 + 1.0 / 216.0)).abs() < 1.0e-4, "{ratio}");
    }

    #[test]
    fn invalid_parameters_are_rejected() {
        let fe = Nuclide::new(26, 56).unwrap();
        let err = ConstantTemperature::new(fe, exact(0.0), exact(0.0), exact(9.0)).unwrap_err();
        assert_eq!(
            err,
            CoreError::InvalidParameter {
                model: "ctm",
                name: "T",
                value: 0.0,
                reason: "must be > 0"
            }
        );
        let err = ConstantTemperature::new(fe, exact(1.0), exact(0.0), exact(-1.0)).unwrap_err();
        assert!(matches!(
            err,
            CoreError::InvalidParameter { name: "sigma2", .. }
        ));
    }

    #[test]
    fn parameter_set_is_checked() {
        let fe = Nuclide::new(26, 56).unwrap();
        let set = ParameterSet::new(vec![Parameter::new("T", exact(1.0), "MeV", "x")]).unwrap();
        let err = ConstantTemperature::from_parameters(fe, set).unwrap_err();
        assert!(matches!(
            err,
            CoreError::MissingParameter { name: "E0", .. }
        ));
    }
}
