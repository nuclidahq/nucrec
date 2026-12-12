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

    /// The mass number is smaller than the atomic number, or larger than
    /// [`MAX_MASS_NUMBER`](crate::nuclide::MAX_MASS_NUMBER).
    #[error(
        "mass number A = {a} is not valid for Z = {z} (need Z <= A <= {max})",
        max = crate::nuclide::MAX_MASS_NUMBER
    )]
    InvalidMassNumber {
        /// Atomic number.
        z: u32,
        /// Mass number.
        a: u32,
    },

    /// The isomer number is larger than the supported maximum.
    #[error("isomer number {0} is larger than the maximum of {max}", max = crate::nuclide::MAX_ISOMER)]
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

    /// Two items in a collection that must have unique names have the same name.
    #[error("duplicate {what} name '{name}'")]
    DuplicateName {
        /// What kind of item, e.g. `"parameter"` or `"model"`.
        what: &'static str,
        /// The repeated name.
        name: String,
    },

    /// A parameter that a model needs is not given.
    #[error("model '{model}' needs parameter '{name}'")]
    MissingParameter {
        /// Model identifier.
        model: &'static str,
        /// Name of the missing parameter.
        name: &'static str,
    },

    /// A parameter is given that the model does not know.
    #[error("model '{model}' has no parameter '{name}' (valid: {valid})")]
    UnknownParameter {
        /// Model identifier.
        model: &'static str,
        /// The unknown name.
        name: String,
        /// The valid names, comma-separated.
        valid: String,
    },

    /// A parameter has the wrong unit.
    #[error("parameter '{name}' of model '{model}' must be in '{expected}', not '{found}'")]
    ParameterUnit {
        /// Model identifier.
        model: &'static str,
        /// Parameter name.
        name: &'static str,
        /// The unit the model uses.
        expected: &'static str,
        /// The unit given.
        found: String,
    },

    /// A parameter value is outside its physical range.
    #[error("parameter '{name}' of model '{model}' = {value} is not valid: {reason}")]
    InvalidParameter {
        /// Model identifier.
        model: &'static str,
        /// Parameter name.
        name: &'static str,
        /// The bad value.
        value: f64,
        /// The rule the value breaks, e.g. `"must be > 0"`.
        reason: &'static str,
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
            (
                CoreError::InvalidIsomer(12),
                "12 is larger than the maximum of 9",
            ),
            (
                CoreError::InvalidMassNumber { z: 1, a: 501 },
                "need Z <= A <= 500",
            ),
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
            (
                CoreError::DuplicateName {
                    what: "parameter",
                    name: "T".into(),
                },
                "duplicate parameter name 'T'",
            ),
            (
                CoreError::MissingParameter {
                    model: "ctm",
                    name: "T",
                },
                "'ctm' needs parameter 'T'",
            ),
            (
                CoreError::UnknownParameter {
                    model: "ctm",
                    name: "Tx".into(),
                    valid: "T, E0".into(),
                },
                "no parameter 'Tx' (valid: T, E0)",
            ),
            (
                CoreError::ParameterUnit {
                    model: "ctm",
                    name: "T",
                    expected: "MeV",
                    found: "keV".into(),
                },
                "in 'MeV', not 'keV'",
            ),
            (
                CoreError::InvalidParameter {
                    model: "ctm",
                    name: "T",
                    value: -1.0,
                    reason: "must be > 0",
                },
                "= -1 is not valid: must be > 0",
            ),
        ];
        for (err, needle) in cases {
            assert!(err.to_string().contains(needle), "{err}");
        }
    }
}
