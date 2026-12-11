//! Nuclear level densities.
//!
//! - [`LevelDensity`]: the trait every level density model implements.
//! - [`spin_distribution`]: the statistical spin distribution shared by phenomenological models.
//! - [`ConstantTemperature`]: the constant-temperature model.
//! - [`MODELS`]: the models of this crate, for the model catalog.
//! - `contract` (tests, or feature `contract`): the checks that every implementation must pass.

mod ctm;
mod spin_dist;

#[cfg(any(test, feature = "contract"))]
pub mod contract;

pub use ctm::ConstantTemperature;
pub use spin_dist::spin_distribution;

use nuc_core::{Energy, Model, ModelInfo, Nuclide, Parity, Spin};

/// A nuclear level density model for one nuclide.
///
/// Level densities are in MeV⁻¹. Below the ground state (Ex < 0) there are no levels, so the
/// density is zero.
///
/// Every implementation must pass `contract::check` (Liskov substitution: the engine can use
/// any model in place of any other).
pub trait LevelDensity: Model + Send + Sync {
    /// The nuclide this instance describes.
    fn nuclide(&self) -> Nuclide;

    /// Total level density ρ(Ex), summed over spin and parity, in MeV⁻¹.
    fn total(&self, ex: Energy) -> f64;

    /// Level density ρ(Ex, J, π) for one spin and parity, in MeV⁻¹.
    ///
    /// Zero for spins of the wrong kind: half-integer J in an even-A nucleus, or integer J in an
    /// odd-A nucleus.
    fn spin_parity(&self, ex: Energy, j: Spin, parity: Parity) -> f64;
}

/// The level density models of this crate.
pub static MODELS: &[&ModelInfo] = &[&ctm::INFO];

#[cfg(test)]
mod tests {
    use super::*;
    use nuc_core::{Catalog, ModelKind};

    #[test]
    fn models_are_level_densities_with_unique_ids() {
        let catalog = Catalog::new(MODELS).unwrap();
        assert_eq!(catalog.len(), MODELS.len());
        assert!(catalog.iter().all(|m| m.kind == ModelKind::LevelDensity));
        assert!(catalog.get("ctm").is_some());
    }
}
