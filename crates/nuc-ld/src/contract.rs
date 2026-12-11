//! Contract tests for [`LevelDensity`] implementations.
//!
//! Every level density model must pass [`check`]. The checks are physical laws that hold for any
//! model, so that the engine can use any model in place of any other (Liskov substitution).
//! Available in this crate's tests, and to other crates with the feature `contract`.

use crate::LevelDensity;
use nuc_core::{Energy, ModelKind, Parity, Spin};

/// Largest 2J summed in the spin sum rule. Spin cut-offs of real nuclei give σ < 15, so
/// R(J) is below 10⁻³⁰ long before J = 100.
const MAX_TWO_J: u32 = 200;

/// Check the level density contract. Panics with a message if a check fails.
///
/// - The metadata is that of a level density, and the parameter set matches it.
/// - Below the ground state the density is zero.
/// - At each energy in `energies` (sorted, ≥ 0): ρ is finite and ≥ 0, and does not decrease
///   with energy (the number of ways to share more energy among nucleons can only grow).
/// - ρ(Ex, J, π) is finite and ≥ 0, and zero for the wrong kind of spin (half-integer J for
///   even A, integer J for odd A: the sum of A spin-½ nucleon angular momenta).
/// - Sum rule: Σ_{J,π} ρ(Ex, J, π) = ρ(Ex) within the relative tolerance `sum_tolerance`.
///
/// # Panics
/// If a check fails, or if `energies` is not sorted or has a negative value.
#[allow(clippy::float_cmp)] // "no levels" is an exact zero
pub fn check(model: &dyn LevelDensity, energies: &[Energy], sum_tolerance: f64) {
    let info = model.info();
    assert_eq!(
        info.kind,
        ModelKind::LevelDensity,
        "{}: wrong kind",
        info.id
    );
    info.check(model.parameters())
        .unwrap_or_else(|e| panic!("{}: parameters do not match metadata: {e}", info.id));
    assert!(
        energies.windows(2).all(|w| w[0] <= w[1]) && energies.iter().all(|e| e.as_mev() >= 0.0),
        "energies must be sorted and >= 0"
    );

    for ex in [-1.0, -1.0e-6] {
        assert_eq!(
            model.total(Energy::mev(ex)),
            0.0,
            "{}: ρ({ex}) != 0",
            info.id
        );
    }

    let odd_a = model.nuclide().a() % 2 == 1;
    let mut previous = 0.0;
    for &ex in energies {
        let total = model.total(ex);
        assert!(
            total.is_finite() && total >= 0.0,
            "{}: ρ({ex}) = {total}",
            info.id
        );
        assert!(total >= previous, "{}: ρ decreases at {ex}", info.id);
        previous = total;

        let mut sum = 0.0;
        for two_j in 0..=MAX_TWO_J {
            for parity in [Parity::Plus, Parity::Minus] {
                let rho = model.spin_parity(ex, Spin::from_two_j(two_j), parity);
                assert!(rho.is_finite() && rho >= 0.0, "{}: ρ(J,π) = {rho}", info.id);
                if (two_j % 2 == 1) != odd_a {
                    assert_eq!(rho, 0.0, "{}: wrong spin kind 2J = {two_j}", info.id);
                }
                sum += rho;
            }
        }
        assert!(
            (sum - total).abs() <= sum_tolerance * total,
            "{}: Σ ρ(J,π) = {sum}, ρ = {total} at {ex}",
            info.id
        );
    }
}

#[cfg(test)]
mod tests {
    //! Each test breaks one law in a fake model and checks that the contract finds it.

    use super::*;
    use crate::{ConstantTemperature, spin_distribution};
    use nuc_core::{Model, ModelInfo, Nuclide, ParameterSet, Uncertain};

    #[derive(Clone, Copy, PartialEq)]
    enum Fault {
        None,
        BelowGround,
        Decreasing,
        WrongSpinKind,
        NoSpinSum,
        WrongParameters,
    }

    /// A CTM-like model for ⁵⁶Fe with one optional fault.
    struct Fake {
        good: ConstantTemperature,
        empty: ParameterSet,
        fault: Fault,
    }

    impl Fake {
        fn new(fault: Fault) -> Self {
            let x = |v| Uncertain::exact(v).unwrap();
            let good =
                ConstantTemperature::new(Nuclide::new(26, 56).unwrap(), x(1.3), x(0.4), x(9.0))
                    .unwrap();
            Self {
                good,
                empty: ParameterSet::default(),
                fault,
            }
        }
    }

    impl Model for Fake {
        fn info(&self) -> &'static ModelInfo {
            self.good.info()
        }
        fn parameters(&self) -> &ParameterSet {
            if self.fault == Fault::WrongParameters {
                &self.empty
            } else {
                self.good.parameters()
            }
        }
    }

    impl LevelDensity for Fake {
        fn nuclide(&self) -> Nuclide {
            self.good.nuclide()
        }
        fn total(&self, ex: Energy) -> f64 {
            match self.fault {
                Fault::BelowGround if ex.as_mev() < 0.0 => 1.0,
                Fault::Decreasing if ex.as_mev() >= 0.0 => 1.0 / (1.0 + ex.as_mev()),
                _ => self.good.total(ex),
            }
        }
        fn spin_parity(&self, ex: Energy, j: Spin, _parity: Parity) -> f64 {
            // Same form as the CTM, but built on this model's own total density.
            let share = 0.5 * spin_distribution(j, 9.0) * self.total(ex);
            let allowed = !j.is_half_integer(); // even A
            match self.fault {
                Fault::WrongSpinKind => share,
                Fault::NoSpinSum => 0.0,
                _ if allowed => share,
                _ => 0.0,
            }
        }
    }

    fn run(fault: Fault) {
        check(&Fake::new(fault), &[0.0, 1.0, 2.0].map(Energy::mev), 1.0e-2);
    }

    #[test]
    fn good_model_passes() {
        run(Fault::None);
    }

    #[test]
    #[should_panic(expected = "parameters do not match")]
    fn finds_wrong_parameters() {
        run(Fault::WrongParameters);
    }

    #[test]
    #[should_panic(expected = "ρ(-1) != 0")]
    fn finds_levels_below_ground() {
        run(Fault::BelowGround);
    }

    #[test]
    #[should_panic(expected = "ρ decreases")]
    fn finds_decreasing_density() {
        run(Fault::Decreasing);
    }

    #[test]
    #[should_panic(expected = "wrong spin kind")]
    fn finds_wrong_spin_kind() {
        run(Fault::WrongSpinKind);
    }

    #[test]
    #[should_panic(expected = "Σ ρ(J,π)")]
    fn finds_broken_sum_rule() {
        run(Fault::NoSpinSum);
    }

    #[test]
    #[should_panic(expected = "sorted")]
    fn rejects_unsorted_energies() {
        check(
            &Fake::new(Fault::None),
            &[2.0, 1.0].map(Energy::mev),
            1.0e-2,
        );
    }
}
