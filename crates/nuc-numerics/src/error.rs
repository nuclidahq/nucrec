//! Errors of the numerical methods.

use thiserror::Error;

/// An error from a numerical method.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum NumericsError {
    /// An argument is outside the domain of the method.
    #[error("argument {name} = {value} is not valid: {reason}")]
    InvalidArgument {
        /// Argument name.
        name: &'static str,
        /// The value given.
        value: f64,
        /// The rule it breaks.
        reason: &'static str,
    },
    /// An iteration did not converge within its limit.
    #[error("{method} did not converge in {iterations} iterations")]
    NoConvergence {
        /// The method, e.g. `"Coulomb CF1"`.
        method: &'static str,
        /// The iteration limit.
        iterations: usize,
    },
    /// A result is too large or too small for f64.
    #[error("{what} is outside the range of f64")]
    Overflow {
        /// The quantity, e.g. `"Coulomb G_L"`.
        what: &'static str,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_name_the_problem() {
        let e = NumericsError::InvalidArgument {
            name: "rho",
            value: -1.0,
            reason: "must be > 0",
        };
        assert_eq!(e.to_string(), "argument rho = -1 is not valid: must be > 0");
        let e = NumericsError::NoConvergence {
            method: "Coulomb CF1",
            iterations: 10,
        };
        assert_eq!(
            e.to_string(),
            "Coulomb CF1 did not converge in 10 iterations"
        );
        let e = NumericsError::Overflow {
            what: "Coulomb G_L",
        };
        assert_eq!(e.to_string(), "Coulomb G_L is outside the range of f64");
    }
}
