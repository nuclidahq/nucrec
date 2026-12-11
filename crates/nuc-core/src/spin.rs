//! Exact spin and parity.
//!
//! Spins are stored as twice their value (`2J`) in an unsigned integer, so half-integer spins
//! are exact and coupling rules are integer arithmetic.

use crate::error::CoreError;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::Mul;

/// A spin (angular momentum quantum number) J ≥ 0, stored as 2J.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Spin {
    two_j: u32,
}

impl Spin {
    /// Spin from twice its value: `from_two_j(1)` is J = 1/2.
    pub const fn from_two_j(two_j: u32) -> Self {
        Self { two_j }
    }

    /// Integer spin J.
    pub const fn integer(j: u32) -> Self {
        Self { two_j: 2 * j }
    }

    /// Spin from a floating-point value, which must be a non-negative multiple of 1/2.
    ///
    /// # Errors
    /// [`CoreError::InvalidSpin`] if the value is negative, not finite, too large, or not a
    /// multiple of 1/2.
    pub fn from_f64(j: f64) -> Result<Self, CoreError> {
        let two_j = 2.0 * j;
        if j.is_finite() && j >= 0.0 && two_j <= f64::from(u32::MAX) && two_j.fract() == 0.0 {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            Ok(Self {
                two_j: two_j as u32,
            })
        } else {
            Err(CoreError::InvalidSpin(j))
        }
    }

    /// Twice the spin, 2J.
    pub const fn two_j(self) -> u32 {
        self.two_j
    }

    /// The spin as a floating-point number.
    pub fn as_f64(self) -> f64 {
        f64::from(self.two_j) / 2.0
    }

    /// True for half-integer spins (1/2, 3/2, ...).
    pub const fn is_half_integer(self) -> bool {
        self.two_j % 2 == 1
    }

    /// Number of magnetic substates, 2J + 1.
    pub const fn multiplicity(self) -> u32 {
        self.two_j + 1
    }

    /// All total spins J allowed by coupling `self` and `other`:
    /// |j₁ − j₂|, |j₁ − j₂| + 1, ..., j₁ + j₂ (triangle rule).
    pub fn couple(self, other: Spin) -> impl Iterator<Item = Spin> {
        let lo = self.two_j.abs_diff(other.two_j);
        let hi = self.two_j + other.two_j;
        (lo..=hi).step_by(2).map(Spin::from_two_j)
    }
}

impl fmt::Display for Spin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_half_integer() {
            write!(f, "{}/2", self.two_j)
        } else {
            write!(f, "{}", self.two_j / 2)
        }
    }
}

/// Parity, + or −.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Parity {
    /// Positive parity.
    Plus,
    /// Negative parity.
    Minus,
}

impl Parity {
    /// Parity of an orbital angular momentum l: (−1)^l.
    pub const fn from_orbital(l: u32) -> Self {
        if l % 2 == 0 { Self::Plus } else { Self::Minus }
    }

    /// The sign: +1 or −1.
    pub const fn sign(self) -> i32 {
        match self {
            Self::Plus => 1,
            Self::Minus => -1,
        }
    }
}

impl Mul for Parity {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        if self == rhs { Self::Plus } else { Self::Minus }
    }
}

impl fmt::Display for Parity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Plus => "+",
            Self::Minus => "-",
        })
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // exact values (stored constants, exact unit factors) are compared exactly
mod tests {
    use super::*;

    #[test]
    fn construction_and_accessors() {
        let half = Spin::from_two_j(1);
        assert_eq!(half.two_j(), 1);
        assert_eq!(half.as_f64(), 0.5);
        assert!(half.is_half_integer());
        assert_eq!(half.multiplicity(), 2);
        assert_eq!(Spin::integer(3).two_j(), 6);
        assert!(!Spin::integer(3).is_half_integer());
        assert_eq!(Spin::from_f64(2.5).unwrap(), Spin::from_two_j(5));
        assert_eq!(Spin::from_f64(0.0).unwrap(), Spin::integer(0));
    }

    #[test]
    fn invalid_spins() {
        for j in [-0.5, 0.3, f64::NAN, f64::INFINITY, 3.0e9] {
            assert!(Spin::from_f64(j).is_err(), "{j}");
        }
    }

    #[test]
    fn triangle_rule() {
        // 1/2 ⊗ 1/2 = 0 ⊕ 1
        let s: Vec<_> = Spin::from_two_j(1).couple(Spin::from_two_j(1)).collect();
        assert_eq!(s, vec![Spin::integer(0), Spin::integer(1)]);
        // 1 ⊗ 3/2 = 1/2 ⊕ 3/2 ⊕ 5/2
        let s: Vec<_> = Spin::integer(1).couple(Spin::from_two_j(3)).collect();
        assert_eq!(
            s,
            vec![
                Spin::from_two_j(1),
                Spin::from_two_j(3),
                Spin::from_two_j(5)
            ]
        );
        // 0 ⊗ j = j
        let s: Vec<_> = Spin::integer(0).couple(Spin::from_two_j(7)).collect();
        assert_eq!(s, vec![Spin::from_two_j(7)]);
    }

    #[test]
    fn coupling_conserves_number_of_states() {
        // Σ_J (2J + 1) = (2j₁ + 1)(2j₂ + 1) for every pair: the coupled basis has the same
        // dimension as the product basis.
        for a in 0..12 {
            for b in 0..12 {
                let (j1, j2) = (Spin::from_two_j(a), Spin::from_two_j(b));
                let sum: u32 = j1.couple(j2).map(Spin::multiplicity).sum();
                assert_eq!(sum, j1.multiplicity() * j2.multiplicity());
            }
        }
    }

    #[test]
    fn coupling_order_does_not_matter() {
        let a: Vec<_> = Spin::from_two_j(3).couple(Spin::integer(4)).collect();
        let b: Vec<_> = Spin::integer(4).couple(Spin::from_two_j(3)).collect();
        assert_eq!(a, b);
    }

    #[test]
    fn display() {
        assert_eq!(Spin::from_two_j(1).to_string(), "1/2");
        assert_eq!(Spin::from_two_j(7).to_string(), "7/2");
        assert_eq!(Spin::integer(2).to_string(), "2");
        assert_eq!(Parity::Plus.to_string(), "+");
        assert_eq!(Parity::Minus.to_string(), "-");
    }

    #[test]
    fn parity_rules() {
        assert_eq!(Parity::from_orbital(0), Parity::Plus);
        assert_eq!(Parity::from_orbital(1), Parity::Minus);
        assert_eq!(Parity::from_orbital(2), Parity::Plus);
        assert_eq!(Parity::Plus * Parity::Plus, Parity::Plus);
        assert_eq!(Parity::Plus * Parity::Minus, Parity::Minus);
        assert_eq!(Parity::Minus * Parity::Plus, Parity::Minus);
        assert_eq!(Parity::Minus * Parity::Minus, Parity::Plus);
        assert_eq!(Parity::Plus.sign(), 1);
        assert_eq!(Parity::Minus.sign(), -1);
        // (−1)^l₁ (−1)^l₂ = (−1)^(l₁ + l₂)
        for l1 in 0..6 {
            for l2 in 0..6 {
                assert_eq!(
                    Parity::from_orbital(l1) * Parity::from_orbital(l2),
                    Parity::from_orbital(l1 + l2)
                );
            }
        }
    }

    #[test]
    fn serde_round_trip() {
        let s = Spin::from_two_j(3);
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(serde_json::from_str::<Spin>(&json).unwrap(), s);
        let p = Parity::Minus;
        let json = serde_json::to_string(&p).unwrap();
        assert_eq!(serde_json::from_str::<Parity>(&json).unwrap(), p);
    }
}
