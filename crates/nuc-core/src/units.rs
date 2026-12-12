//! Typed physical quantities.
//!
//! Each quantity is a thin wrapper around `f64` in one fixed internal unit:
//!
//! | Type | Internal unit |
//! |---|---|
//! | [`Energy`] | MeV |
//! | [`Length`] | fm |
//! | [`CrossSection`] | mb |
//!
//! Constructors and accessors name the unit, so a value can not be used in the wrong unit by
//! mistake. Arithmetic is defined only where the result has the same dimension. These types do
//! not check for NaN or infinity: validate input at the boundary (config, data sources).

use serde::{Deserialize, Serialize};
use std::fmt;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

macro_rules! quantity {
    ($(#[$meta:meta])* $name:ident, $unit:literal) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(f64);

        impl $name {
            /// The zero value.
            pub const ZERO: Self = Self(0.0);

            /// Absolute value.
            #[must_use]
            pub fn abs(self) -> Self {
                Self(self.0.abs())
            }

            /// True if the value is finite (not NaN or infinite).
            pub fn is_finite(self) -> bool {
                self.0.is_finite()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                if let Some(p) = f.precision() {
                    write!(f, "{:.*} {}", p, self.0, $unit)
                } else {
                    write!(f, "{} {}", self.0, $unit)
                }
            }
        }

        impl Add for $name {
            type Output = Self;
            fn add(self, rhs: Self) -> Self {
                Self(self.0 + rhs.0)
            }
        }

        impl Sub for $name {
            type Output = Self;
            fn sub(self, rhs: Self) -> Self {
                Self(self.0 - rhs.0)
            }
        }

        impl AddAssign for $name {
            fn add_assign(&mut self, rhs: Self) {
                self.0 += rhs.0;
            }
        }

        impl SubAssign for $name {
            fn sub_assign(&mut self, rhs: Self) {
                self.0 -= rhs.0;
            }
        }

        impl Neg for $name {
            type Output = Self;
            fn neg(self) -> Self {
                Self(-self.0)
            }
        }

        impl Mul<f64> for $name {
            type Output = Self;
            fn mul(self, rhs: f64) -> Self {
                Self(self.0 * rhs)
            }
        }

        impl Mul<$name> for f64 {
            type Output = $name;
            fn mul(self, rhs: $name) -> $name {
                $name(self * rhs.0)
            }
        }

        impl Div<f64> for $name {
            type Output = Self;
            fn div(self, rhs: f64) -> Self {
                Self(self.0 / rhs)
            }
        }

        /// The ratio of two values of the same quantity is a plain number.
        impl Div for $name {
            type Output = f64;
            fn div(self, rhs: Self) -> f64 {
                self.0 / rhs.0
            }
        }
    };
}

quantity!(
    /// An energy. Internal unit: MeV.
    Energy,
    "MeV"
);
quantity!(
    /// A length. Internal unit: fm (10⁻¹⁵ m).
    Length,
    "fm"
);
quantity!(
    /// A cross section. Internal unit: mb (10⁻²⁷ cm²).
    CrossSection,
    "mb"
);

impl Energy {
    /// Energy from a value in MeV.
    pub const fn mev(v: f64) -> Self {
        Self(v)
    }
    /// Energy from a value in keV. Division by the exact 10³ rounds once; multiplication by
    /// 10⁻³, which has no exact binary form, can round twice.
    pub const fn kev(v: f64) -> Self {
        Self(v / 1.0e3)
    }
    /// Energy from a value in eV (one rounding, as for [`Energy::kev`]).
    pub const fn ev(v: f64) -> Self {
        Self(v / 1.0e6)
    }
    /// Value in MeV.
    pub const fn as_mev(self) -> f64 {
        self.0
    }
    /// Value in keV.
    pub const fn as_kev(self) -> f64 {
        self.0 * 1.0e3
    }
    /// Value in eV.
    pub const fn as_ev(self) -> f64 {
        self.0 * 1.0e6
    }
}

impl Length {
    /// Length from a value in fm.
    pub const fn fm(v: f64) -> Self {
        Self(v)
    }
    /// Value in fm.
    pub const fn as_fm(self) -> f64 {
        self.0
    }
}

impl CrossSection {
    /// Cross section from a value in mb.
    pub const fn mb(v: f64) -> Self {
        Self(v)
    }
    /// Cross section from a value in barn (1 b = 1000 mb = 100 fm²).
    pub const fn barn(v: f64) -> Self {
        Self(v * 1.0e3)
    }
    /// Cross section from an area in fm² (1 fm² = 10 mb).
    pub const fn from_fm2(v: f64) -> Self {
        Self(v * 10.0)
    }
    /// Value in mb.
    pub const fn as_mb(self) -> f64 {
        self.0
    }
    /// Value in barn.
    pub const fn as_barn(self) -> f64 {
        self.0 * 1.0e-3
    }
    /// Value in fm².
    pub const fn as_fm2(self) -> f64 {
        self.0 * 0.1
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // exact values (stored constants, exact unit factors) are compared exactly
mod tests {
    use super::*;

    #[test]
    fn energy_unit_conversions() {
        assert_eq!(Energy::mev(2.0).as_mev(), 2.0);
        assert_eq!(Energy::kev(2500.0).as_mev(), 2.5);
        // IEEE 754 division is correctly rounded, so k keV is the double nearest to k·10⁻³
        // MeV. 9 · fl(10⁻³) and 5 · fl(10⁻⁶) are not.
        assert_eq!(Energy::kev(9.0).as_mev(), 9.0e-3);
        assert_eq!(Energy::ev(5.0).as_mev(), 5.0e-6);
        assert!((Energy::ev(0.0253).as_mev() - 2.53e-8).abs() < 1.0e-20);
        assert!((Energy::mev(1.5).as_kev() - 1500.0).abs() < 1.0e-9);
        assert!((Energy::mev(1.5).as_ev() - 1.5e6).abs() < 1.0e-6);
    }

    #[test]
    fn length_unit_conversions() {
        assert_eq!(Length::fm(1.25).as_fm(), 1.25);
    }

    #[test]
    fn cross_section_unit_conversions() {
        // 1 b = 10⁻²⁴ cm² = 100 fm² = 1000 mb.
        assert_eq!(CrossSection::barn(1.0).as_mb(), 1000.0);
        assert_eq!(CrossSection::from_fm2(100.0).as_barn(), 1.0);
        assert_eq!(CrossSection::mb(10.0).as_fm2(), 1.0);
        assert_eq!(CrossSection::mb(250.0).as_mb(), 250.0);
    }

    #[test]
    fn geometric_cross_section_of_a_nucleus() {
        // σ = π R² with R = r₀ A^(1/3), r₀ = 1.2 fm. For A = 56: A^(1/3) = 3.8259,
        // R = 4.5911 fm, σ = 66.217 fm² = 662.2 mb ≈ 0.66 b. Order of magnitude of σ_R for
        // n + ⁵⁶Fe.
        let r = Length::fm(1.2 * 56.0_f64.cbrt());
        let sigma = CrossSection::from_fm2(std::f64::consts::PI * r.as_fm() * r.as_fm());
        assert!((sigma.as_mb() - 662.2).abs() < 0.1, "{sigma}");
    }

    #[test]
    fn arithmetic_keeps_dimension() {
        let mut e = Energy::mev(1.0) + Energy::mev(2.0) - Energy::mev(0.5);
        assert_eq!(e, Energy::mev(2.5));
        e += Energy::mev(1.0);
        e -= Energy::mev(0.5);
        assert_eq!(e, Energy::mev(3.0));
        assert_eq!(-e, Energy::mev(-3.0));
        assert_eq!(e * 2.0, Energy::mev(6.0));
        assert_eq!(2.0 * e, Energy::mev(6.0));
        assert_eq!(e / 2.0, Energy::mev(1.5));
        assert_eq!(e / Energy::mev(1.5), 2.0);
        assert_eq!(Energy::mev(-1.0).abs(), Energy::mev(1.0));
        assert!(Energy::mev(1.0) < Energy::mev(2.0));
        assert_eq!(Energy::ZERO, Energy::default());

        let mut l = Length::fm(1.0) + Length::fm(1.0) - Length::fm(0.5);
        l += Length::fm(0.5);
        l -= Length::fm(1.0);
        assert_eq!(l, Length::fm(1.0));
        assert_eq!(-l, Length::fm(-1.0));
        assert_eq!(l * 3.0, Length::fm(3.0));
        assert_eq!(3.0 * l, Length::fm(3.0));
        assert_eq!(l / 2.0, Length::fm(0.5));
        assert_eq!(l / Length::fm(0.5), 2.0);
        assert_eq!(Length::fm(-2.0).abs(), Length::fm(2.0));
        assert_eq!(Length::ZERO, Length::default());

        let mut s = CrossSection::mb(1.0) + CrossSection::mb(1.0) - CrossSection::mb(0.5);
        s += CrossSection::mb(0.5);
        s -= CrossSection::mb(1.0);
        assert_eq!(s, CrossSection::mb(1.0));
        assert_eq!(-s, CrossSection::mb(-1.0));
        assert_eq!(s * 3.0, CrossSection::mb(3.0));
        assert_eq!(3.0 * s, CrossSection::mb(3.0));
        assert_eq!(s / 2.0, CrossSection::mb(0.5));
        assert_eq!(s / CrossSection::mb(0.5), 2.0);
        assert_eq!(CrossSection::mb(-2.0).abs(), CrossSection::mb(2.0));
        assert_eq!(CrossSection::ZERO, CrossSection::default());
    }

    #[test]
    fn finiteness() {
        assert!(Energy::mev(1.0).is_finite());
        assert!(!Energy::mev(f64::NAN).is_finite());
        assert!(!Length::fm(f64::INFINITY).is_finite());
        assert!(CrossSection::mb(0.0).is_finite());
    }

    #[test]
    fn display_includes_unit() {
        assert_eq!(Energy::mev(14.0).to_string(), "14 MeV");
        assert_eq!(format!("{:.2}", Energy::mev(14.0)), "14.00 MeV");
        assert_eq!(Length::fm(1.5).to_string(), "1.5 fm");
        assert_eq!(format!("{:.1}", Length::fm(1.26)), "1.3 fm");
        assert_eq!(CrossSection::mb(3.0).to_string(), "3 mb");
        assert_eq!(format!("{:.3}", CrossSection::mb(3.0)), "3.000 mb");
    }

    #[test]
    fn serializes_as_plain_number() {
        let json = serde_json::to_string(&Energy::mev(2.5)).unwrap();
        assert_eq!(json, "2.5");
        let back: Energy = serde_json::from_str(&json).unwrap();
        assert_eq!(back, Energy::mev(2.5));
        let l: Length = serde_json::from_str("1.2").unwrap();
        assert_eq!(serde_json::to_string(&l).unwrap(), "1.2");
        let s: CrossSection = serde_json::from_str("3.0").unwrap();
        assert_eq!(serde_json::to_string(&s).unwrap(), "3.0");
    }
}
