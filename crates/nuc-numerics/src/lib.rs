//! Numerical methods for `nucrec`.
//!
//! This crate holds the mathematics that the physics crates share. It knows nothing about
//! nuclei, units or data formats: all inputs and outputs are plain numbers (ADR 0015).
//!
//! - [`angular`]: Wigner 3j and 6j symbols, Clebsch–Gordan and Racah coefficients.
//! - [`mod@legendre`]: Legendre polynomials.
//! - [`quadrature`]: Gauss–Legendre quadrature.
//!
//! Angular momenta are given doubled, as integers (`two_j` = 2j, `two_m` = 2m), so that
//! half-integer values are exact.

pub mod angular;
mod factorial;
pub mod legendre;
pub mod quadrature;

pub use angular::{clebsch_gordan, racah_w, wigner_3j, wigner_6j};
pub use legendre::legendre;
pub use quadrature::GaussLegendre;
