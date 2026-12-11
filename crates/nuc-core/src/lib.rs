//! Core types for `nucrec`.
//!
//! This crate has no physics models (only the [`model::Model`] super-trait) and no file formats. It holds the small, shared value types
//! that every other crate uses:
//!
//! - [`units`]: typed physical quantities (energy, length, cross section);
//! - [`constants`]: CODATA 2022 fundamental constants;
//! - [`element`]: chemical element symbols;
//! - [`nuclide`]: nuclide identifiers (Z, A, isomer);
//! - [`particle`]: light projectiles and ejectiles (n, p, d, t, ³He, α, γ);
//! - [`spin`]: exact spin and parity;
//! - [`parameter`]: values with uncertainties and provenance, and parameter sets;
//! - [`model`]: what all physics models share (metadata, parameters, catalog);
//! - [`error`]: the error type of this crate.

pub mod constants;
pub mod element;
pub mod error;
pub mod model;
pub mod nuclide;
pub mod parameter;
pub mod particle;
pub mod spin;
pub mod units;

pub use error::CoreError;
pub use model::{Catalog, Model, ModelInfo, ModelKind, ParameterSpec};
pub use nuclide::Nuclide;
pub use parameter::{Parameter, ParameterSet, Uncertain};
pub use particle::Particle;
pub use spin::{Parity, Spin};
pub use units::{CrossSection, Energy, Length};
