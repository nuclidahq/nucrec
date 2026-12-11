//! Chemical element symbols, Z = 1 to 118.
//!
//! Source: IUPAC Periodic Table of the Elements (names and symbols of elements 113, 115, 117 and
//! 118 approved in 2016).

use crate::error::CoreError;

/// Largest atomic number with an approved element symbol.
pub const MAX_Z: u32 = 118;

/// Element symbols, indexed by Z − 1.
const SYMBOLS: [&str; MAX_Z as usize] = [
    "H", "He", "Li", "Be", "B", "C", "N", "O", "F", "Ne", // 1-10
    "Na", "Mg", "Al", "Si", "P", "S", "Cl", "Ar", "K", "Ca", // 11-20
    "Sc", "Ti", "V", "Cr", "Mn", "Fe", "Co", "Ni", "Cu", "Zn", // 21-30
    "Ga", "Ge", "As", "Se", "Br", "Kr", "Rb", "Sr", "Y", "Zr", // 31-40
    "Nb", "Mo", "Tc", "Ru", "Rh", "Pd", "Ag", "Cd", "In", "Sn", // 41-50
    "Sb", "Te", "I", "Xe", "Cs", "Ba", "La", "Ce", "Pr", "Nd", // 51-60
    "Pm", "Sm", "Eu", "Gd", "Tb", "Dy", "Ho", "Er", "Tm", "Yb", // 61-70
    "Lu", "Hf", "Ta", "W", "Re", "Os", "Ir", "Pt", "Au", "Hg", // 71-80
    "Tl", "Pb", "Bi", "Po", "At", "Rn", "Fr", "Ra", "Ac", "Th", // 81-90
    "Pa", "U", "Np", "Pu", "Am", "Cm", "Bk", "Cf", "Es", "Fm", // 91-100
    "Md", "No", "Lr", "Rf", "Db", "Sg", "Bh", "Hs", "Mt", "Ds", // 101-110
    "Rg", "Cn", "Nh", "Fl", "Mc", "Lv", "Ts", "Og", // 111-118
];

/// The symbol of the element with atomic number `z`.
///
/// # Errors
/// [`CoreError::InvalidAtomicNumber`] if `z` is not in `1..=118`.
pub fn symbol(z: u32) -> Result<&'static str, CoreError> {
    if (1..=MAX_Z).contains(&z) {
        Ok(SYMBOLS[(z - 1) as usize])
    } else {
        Err(CoreError::InvalidAtomicNumber(z))
    }
}

/// The atomic number of an element symbol. Letter case is ignored (`fe`, `FE`, `Fe`).
///
/// # Errors
/// [`CoreError::UnknownElement`] if the text is not an element symbol.
pub fn atomic_number(symbol: &str) -> Result<u32, CoreError> {
    SYMBOLS
        .iter()
        .zip(1..)
        .find(|(s, _)| s.eq_ignore_ascii_case(symbol))
        .map(|(_, z)| z)
        .ok_or_else(|| CoreError::UnknownElement(symbol.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_elements() {
        // Spot checks across the table, including period boundaries and the f-blocks.
        let cases = [
            (1, "H"),
            (2, "He"),
            (8, "O"),
            (10, "Ne"),
            (18, "Ar"),
            (26, "Fe"),
            (36, "Kr"),
            (43, "Tc"),
            (54, "Xe"),
            (57, "La"),
            (61, "Pm"),
            (71, "Lu"),
            (79, "Au"),
            (82, "Pb"),
            (86, "Rn"),
            (89, "Ac"),
            (92, "U"),
            (94, "Pu"),
            (103, "Lr"),
            (110, "Ds"),
            (118, "Og"),
        ];
        for (z, s) in cases {
            assert_eq!(symbol(z).unwrap(), s);
            assert_eq!(atomic_number(s).unwrap(), z);
        }
    }

    #[test]
    fn round_trip_all_elements() {
        for z in 1..=MAX_Z {
            assert_eq!(atomic_number(symbol(z).unwrap()).unwrap(), z);
        }
    }

    #[test]
    fn symbols_are_unique_and_well_formed() {
        for (i, a) in SYMBOLS.iter().enumerate() {
            let mut chars = a.chars();
            assert!(chars.next().unwrap().is_ascii_uppercase(), "{a}");
            assert!(chars.all(|c| c.is_ascii_lowercase()), "{a}");
            assert!(a.len() <= 2, "{a}");
            for b in &SYMBOLS[i + 1..] {
                assert!(!a.eq_ignore_ascii_case(b), "duplicate {a}");
            }
        }
    }

    #[test]
    fn case_is_ignored() {
        assert_eq!(atomic_number("fe").unwrap(), 26);
        assert_eq!(atomic_number("FE").unwrap(), 26);
    }

    #[test]
    fn invalid_input() {
        assert_eq!(symbol(0), Err(CoreError::InvalidAtomicNumber(0)));
        assert_eq!(symbol(119), Err(CoreError::InvalidAtomicNumber(119)));
        assert_eq!(
            atomic_number("Xx"),
            Err(CoreError::UnknownElement("Xx".into()))
        );
        assert!(atomic_number("").is_err());
    }
}
