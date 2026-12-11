//! Error type for the core crate.

use thiserror::Error;

/// Errors from constructing or parsing core values.
///
/// Each variant names the bad input, so that a user can correct it.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum CoreError {
    /// The atomic number is not that of a known element (1 to 118).
    #[error("atomic number Z = {0} is not in the range 1..=118")]
    InvalidAtomicNumber(u32),

    /// The mass number is zero or smaller than the atomic number.
    #[error("mass number A = {a} is not valid for Z = {z} (need A >= Z and A >= 1)")]
    InvalidMassNumber {
        /// Atomic number.
        z: u32,
        /// Mass number.
        a: u32,
    },

    /// The isomer number is larger than the supported maximum.
    #[error("isomer number {0} is larger than the maximum of 9")]
    InvalidIsomer(u32),

    /// The text is not a known element symbol.
    #[error("unknown element symbol '{0}'")]
    UnknownElement(String),

    /// The text is not a valid nuclide name.
    #[error("cannot read nuclide '{0}' (examples: Fe56, Fe-56, 56Fe, Am242m)")]
    InvalidNuclide(String),

    /// The text is not a known particle.
    #[error("unknown particle '{0}' (valid: n, p, d, t, h, a, g)")]
    UnknownParticle(String),

    /// The value is not a valid spin (a non-negative multiple of 1/2).
    #[error("spin {0} is not a non-negative multiple of 1/2")]
    InvalidSpin(f64),

    /// A value or its uncertainty is not finite, or the uncertainty is negative.
    #[error("invalid uncertain value: value = {value}, standard deviation = {std_dev}")]
    InvalidUncertainty {
        /// Central value.
        value: f64,
        /// Standard deviation.
        std_dev: f64,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_name_the_bad_input() {
        let cases = [
            (CoreError::InvalidAtomicNumber(0), "Z = 0"),
            (CoreError::InvalidMassNumber { z: 26, a: 20 }, "A = 20"),
            (CoreError::InvalidIsomer(12), "12"),
            (CoreError::UnknownElement("Xx".into()), "'Xx'"),
            (CoreError::InvalidNuclide("Fe".into()), "'Fe'"),
            (CoreError::UnknownParticle("q".into()), "'q'"),
            (CoreError::InvalidSpin(0.3), "0.3"),
            (
                CoreError::InvalidUncertainty {
                    value: 1.0,
                    std_dev: -1.0,
                },
                "-1",
            ),
        ];
        for (err, needle) in cases {
            assert!(err.to_string().contains(needle), "{err}");
        }
    }
}
