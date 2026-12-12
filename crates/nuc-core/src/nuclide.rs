//! Nuclide identifiers.

use crate::element;
use crate::error::CoreError;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// Largest isomer number that a [`Nuclide`] can hold.
pub const MAX_ISOMER: u32 = 9;

/// Largest mass number that a [`Nuclide`] can hold.
///
/// The heaviest known nuclide is ²⁹⁴Og. The bound is far past that and past the neutron drip
/// lines that mass models predict for Z ≤ 120 (Erler et al., Nature 486 (2012) 509). It keeps
/// A below 1000, so that [`Nuclide::za`] = 1000 Z + A can not mix A into Z or overflow.
pub const MAX_MASS_NUMBER: u32 = 500;

/// A nuclide: atomic number Z, mass number A and isomer number (0 = ground state).
///
/// A `Nuclide` is only an identifier. It holds no masses or levels; those come from data
/// sources.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "RawNuclide")]
pub struct Nuclide {
    z: u32,
    a: u32,
    isomer: u32,
}

impl Nuclide {
    /// A ground-state nuclide.
    ///
    /// # Errors
    /// - [`CoreError::InvalidAtomicNumber`] if Z is not in `1..=118`;
    /// - [`CoreError::InvalidMassNumber`] if A < Z or A > [`MAX_MASS_NUMBER`].
    pub fn new(z: u32, a: u32) -> Result<Self, CoreError> {
        element::symbol(z)?;
        if a < z || a > MAX_MASS_NUMBER {
            return Err(CoreError::InvalidMassNumber { z, a });
        }
        Ok(Self { z, a, isomer: 0 })
    }

    /// The same nuclide in isomeric state `isomer` (0 = ground state, 1 = first isomer, ...).
    ///
    /// # Errors
    /// [`CoreError::InvalidIsomer`] if `isomer` > [`MAX_ISOMER`].
    pub fn with_isomer(self, isomer: u32) -> Result<Self, CoreError> {
        if isomer > MAX_ISOMER {
            return Err(CoreError::InvalidIsomer(isomer));
        }
        Ok(Self { isomer, ..self })
    }

    /// Atomic (proton) number Z.
    pub const fn z(self) -> u32 {
        self.z
    }

    /// Neutron number N = A − Z.
    pub const fn n(self) -> u32 {
        self.a - self.z
    }

    /// Mass number A.
    pub const fn a(self) -> u32 {
        self.a
    }

    /// Isomer number (0 = ground state).
    pub const fn isomer(self) -> u32 {
        self.isomer
    }

    /// The identifier ZA = 1000 Z + A (isomer not included).
    pub const fn za(self) -> u32 {
        1000 * self.z + self.a
    }

    /// Element symbol.
    pub fn symbol(self) -> &'static str {
        // Z was checked when the nuclide was made, so the lookup can not fail.
        element::symbol(self.z).unwrap_or("?")
    }

    /// Isospin projection T_z = (N − Z)/2, stored as 2T_z = N − Z.
    pub fn two_tz(self) -> i64 {
        i64::from(self.n()) - i64::from(self.z)
    }
}

/// The serialized form of a [`Nuclide`]. Deserialization goes through
/// [`Nuclide::new`] and [`Nuclide::with_isomer`], so that a file can not make a nuclide that
/// breaks their rules.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawNuclide {
    z: u32,
    a: u32,
    isomer: u32,
}

impl TryFrom<RawNuclide> for Nuclide {
    type Error = CoreError;

    fn try_from(raw: RawNuclide) -> Result<Self, Self::Error> {
        Nuclide::new(raw.z, raw.a)?.with_isomer(raw.isomer)
    }
}

impl fmt::Display for Nuclide {
    /// Formats as `Fe56`, `Am242m` (first isomer) or `Ta180m2` (second isomer).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.symbol(), self.a)?;
        match self.isomer {
            0 => Ok(()),
            1 => f.write_str("m"),
            k => write!(f, "m{k}"),
        }
    }
}

impl FromStr for Nuclide {
    type Err = CoreError;

    /// Reads `Fe56`, `fe56`, `Fe-56`, `56Fe`, `Am242m`, `Am242m1`, `Ta180m2`. The ground
    /// state has no suffix: `Fe56m0` is not valid, so that each nuclide has one name.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bad = || CoreError::InvalidNuclide(s.to_string());
        let text = s.trim();
        let first = text.chars().next().ok_or_else(bad)?;

        let (symbol, digits, isomer_text) = if first.is_ascii_digit() {
            // Mass first: "56Fe".
            let split = text.find(|c: char| !c.is_ascii_digit()).ok_or_else(bad)?;
            (&text[split..], &text[..split], "")
        } else {
            // Symbol first: "Fe56", "Fe-56", "Am242m2".
            let split = text
                .find(|c: char| !c.is_ascii_alphabetic())
                .ok_or_else(bad)?;
            let rest = text[split..].strip_prefix('-').unwrap_or(&text[split..]);
            let end = rest
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(rest.len());
            (&text[..split], &rest[..end], &rest[end..])
        };

        if digits.is_empty() || !symbol.chars().all(|c| c.is_ascii_alphabetic()) {
            return Err(bad());
        }
        let a: u32 = digits.parse().map_err(|_| bad())?;
        let isomer = match isomer_text {
            "" => 0,
            "m" => 1,
            other => other
                .strip_prefix('m')
                .filter(|k| !k.starts_with('0'))
                .and_then(|k| k.parse().ok())
                .ok_or_else(bad)?,
        };
        Nuclide::new(element::atomic_number(symbol)?, a)?.with_isomer(isomer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fe56() -> Nuclide {
        Nuclide::new(26, 56).unwrap()
    }

    #[test]
    fn numbers() {
        let n = fe56();
        assert_eq!((n.z(), n.n(), n.a(), n.isomer()), (26, 30, 56, 0));
        assert_eq!(n.za(), 26056);
        assert_eq!(n.symbol(), "Fe");
        assert_eq!(n.two_tz(), 4);
        // ³He: N − Z = −1.
        assert_eq!(Nuclide::new(2, 3).unwrap().two_tz(), -1);
        // ²⁰⁸Pb: Z = 82, N = 126 (doubly magic).
        let pb = Nuclide::new(82, 208).unwrap();
        assert_eq!((pb.z(), pb.n()), (82, 126));
    }

    #[test]
    fn invalid_nuclides() {
        assert_eq!(Nuclide::new(0, 1), Err(CoreError::InvalidAtomicNumber(0)));
        assert_eq!(
            Nuclide::new(119, 300),
            Err(CoreError::InvalidAtomicNumber(119))
        );
        assert_eq!(
            Nuclide::new(26, 20),
            Err(CoreError::InvalidMassNumber { z: 26, a: 20 })
        );
        assert_eq!(fe56().with_isomer(10), Err(CoreError::InvalidIsomer(10)));
        assert_eq!(
            Nuclide::new(118, 501),
            Err(CoreError::InvalidMassNumber { z: 118, a: 501 })
        );
        // The bound must admit the heaviest nuclide known, ²⁹⁴Og
        // (Oganessian et al., Phys. Rev. C 74 (2006) 044602).
        assert!(Nuclide::new(118, 294).is_ok());
        let max = Nuclide::new(118, MAX_MASS_NUMBER).unwrap();
        assert_eq!(max.za(), 118_500);
    }

    #[test]
    fn display() {
        assert_eq!(fe56().to_string(), "Fe56");
        let am = Nuclide::new(95, 242).unwrap().with_isomer(1).unwrap();
        assert_eq!(am.to_string(), "Am242m");
        let ta = Nuclide::new(73, 180).unwrap().with_isomer(2).unwrap();
        assert_eq!(ta.to_string(), "Ta180m2");
    }

    #[test]
    fn parse_valid_forms() {
        for text in ["Fe56", "fe56", "FE56", "Fe-56", "56Fe", "56fe", " Fe56 "] {
            assert_eq!(text.parse::<Nuclide>().unwrap(), fe56(), "{text}");
        }
        let am: Nuclide = "Am242m".parse().unwrap();
        assert_eq!((am.z(), am.a(), am.isomer()), (95, 242, 1));
        let am1: Nuclide = "Am242m1".parse().unwrap();
        assert_eq!(am1, am);
        let ta: Nuclide = "Ta180m2".parse().unwrap();
        assert_eq!(ta.isomer(), 2);
        let h1: Nuclide = "H1".parse().unwrap();
        assert_eq!((h1.z(), h1.a()), (1, 1));
    }

    #[test]
    fn parse_round_trips_display() {
        for (z, a, m) in [
            (1, 2, 0),
            (26, 56, 0),
            (92, 235, 0),
            (95, 242, 1),
            (73, 180, 2),
        ] {
            let n = Nuclide::new(z, a).unwrap().with_isomer(m).unwrap();
            assert_eq!(n.to_string().parse::<Nuclide>().unwrap(), n);
        }
    }

    #[test]
    fn parse_invalid_forms() {
        let invalid = [
            "",
            "   ",
            "Fe",
            "56",
            "Fe56x",
            "Fe56mx",
            "Fe56m10",
            "Fe56m0",
            "Am242m01",
            "Fe501",
            "Fe-",
            "F3e56",
            "56Fe7",
            "Fe99999999999",
        ];
        for text in invalid {
            assert!(text.parse::<Nuclide>().is_err(), "{text:?}");
        }
        assert_eq!(
            "Xx12".parse::<Nuclide>(),
            Err(CoreError::UnknownElement("Xx".into()))
        );
        assert_eq!(
            "Fe20".parse::<Nuclide>(),
            Err(CoreError::InvalidMassNumber { z: 26, a: 20 })
        );
    }

    #[test]
    fn ordering_is_by_z_then_a() {
        let mut v = [
            Nuclide::new(26, 57).unwrap(),
            Nuclide::new(8, 16).unwrap(),
            fe56(),
        ];
        v.sort();
        let names: Vec<_> = v.iter().map(ToString::to_string).collect();
        assert_eq!(names, ["O16", "Fe56", "Fe57"]);
    }

    /// A formatter target that always fails, to test error propagation in `Display`.
    struct FailingWriter;
    impl std::fmt::Write for FailingWriter {
        fn write_str(&mut self, _: &str) -> std::fmt::Result {
            Err(std::fmt::Error)
        }
    }

    #[test]
    fn display_propagates_formatter_errors() {
        use std::fmt::Write as _;
        let am = Nuclide::new(95, 242).unwrap().with_isomer(1).unwrap();
        assert!(write!(FailingWriter, "{am}").is_err());
    }

    #[test]
    fn serde_round_trip() {
        let ta = Nuclide::new(73, 180).unwrap().with_isomer(2).unwrap();
        for n in [fe56(), ta] {
            let json = serde_json::to_string(&n).unwrap();
            assert_eq!(serde_json::from_str::<Nuclide>(&json).unwrap(), n);
        }
    }

    /// A file can not make a nuclide that [`Nuclide::new`] would refuse.
    #[test]
    fn deserialize_checks_the_rules() {
        let cases = [
            (r#"{"z":26,"a":20,"isomer":0}"#, "A = 20"),
            (r#"{"z":0,"a":1,"isomer":0}"#, "Z = 0"),
            (r#"{"z":26,"a":56,"isomer":10}"#, "isomer number 10"),
            (r#"{"z":26,"a":56}"#, "missing field"),
            (r#"{"z":26,"a":56,"isomer":0,"x":1}"#, "unknown field"),
        ];
        for (json, needle) in cases {
            let err = serde_json::from_str::<Nuclide>(json).unwrap_err();
            assert!(err.to_string().contains(needle), "{json}: {err}");
        }
    }
}
