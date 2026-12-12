//! Adaptive integration of ordinary differential equations.
//!
//! [`integrate`] solves y′ = f(x, y) for a system of N first-order equations with the
//! explicit Runge–Kutta pair of Dormand and Prince, order 5 with an embedded order-4 error
//! estimate (J. R. Dormand and P. J. Prince, *J. Comput. Appl. Math.* 6 (1980) 19). The
//! step size follows the standard controller of Hairer, Nørsett and Wanner, *Solving
//! Ordinary Differential Equations I*, 2nd ed., Springer (1993), §II.4.
//!
//! **Accuracy:** the error is controlled per step, so the global error is not bounded by the
//! tolerances. On the test problems (exponential growth and the harmonic oscillator over
//! about 16 periods) the global relative error is below 100 × `rtol` for `rtol` ≥ 1e-12.

use crate::error::NumericsError;

/// The largest number of steps (accepted or rejected) that [`integrate`] takes.
pub const MAX_STEPS: usize = 1_000_000;

// Dormand–Prince 5(4) coefficients (Hairer, Nørsett and Wanner, Table II.5.2).
const C2: f64 = 1.0 / 5.0;
const C3: f64 = 3.0 / 10.0;
const C4: f64 = 4.0 / 5.0;
const C5: f64 = 8.0 / 9.0;
const A21: f64 = 1.0 / 5.0;
const A31: f64 = 3.0 / 40.0;
const A32: f64 = 9.0 / 40.0;
const A41: f64 = 44.0 / 45.0;
const A42: f64 = -56.0 / 15.0;
const A43: f64 = 32.0 / 9.0;
const A51: f64 = 19372.0 / 6561.0;
const A52: f64 = -25360.0 / 2187.0;
const A53: f64 = 64448.0 / 6561.0;
const A54: f64 = -212.0 / 729.0;
const A61: f64 = 9017.0 / 3168.0;
const A62: f64 = -355.0 / 33.0;
const A63: f64 = 46732.0 / 5247.0;
const A64: f64 = 49.0 / 176.0;
const A65: f64 = -5103.0 / 18656.0;
const B1: f64 = 35.0 / 384.0;
const B3: f64 = 500.0 / 1113.0;
const B4: f64 = 125.0 / 192.0;
const B5: f64 = -2187.0 / 6784.0;
const B6: f64 = 11.0 / 84.0;
// Differences between the order-5 and order-4 weights.
const E1: f64 = 71.0 / 57600.0;
const E3: f64 = -71.0 / 16695.0;
const E4: f64 = 71.0 / 1920.0;
const E5: f64 = -17253.0 / 339_200.0;
const E6: f64 = 22.0 / 525.0;
const E7: f64 = -1.0 / 40.0;

/// y + h Σ cᵢ kᵢ.
fn combine<const N: usize>(y: &[f64; N], h: f64, terms: &[(f64, &[f64; N])]) -> [f64; N] {
    let mut out = *y;
    for (i, o) in out.iter_mut().enumerate() {
        let s: f64 = terms.iter().map(|(c, k)| c * k[i]).sum();
        *o += h * s;
    }
    out
}

/// Integrates y′ = f(x, y) from (x0, y0) to x1 and returns y(x1).
///
/// `x1` may be smaller than `x0` (inward integration). Each step keeps the estimated local
/// error of every component below `atol + rtol·|y|`.
///
/// # Errors
///
/// - [`NumericsError::InvalidArgument`] if `x0` or `x1` is not finite, `rtol` is not
///   positive or `atol` is negative (or either is not finite).
/// - [`NumericsError::NoConvergence`] if the end is not reached in [`MAX_STEPS`] steps,
///   for example when the solution has a singularity in the interval.
pub fn integrate<const N: usize>(
    f: impl Fn(f64, &[f64; N]) -> [f64; N],
    x0: f64,
    y0: [f64; N],
    x1: f64,
    rtol: f64,
    atol: f64,
) -> Result<[f64; N], NumericsError> {
    integrate_limited(&f, x0, y0, x1, rtol, atol, MAX_STEPS)
}

/// Checks the arguments of [`integrate`].
fn check_arguments(x0: f64, x1: f64, rtol: f64, atol: f64) -> Result<(), NumericsError> {
    for (name, value) in [("x0", x0), ("x1", x1)] {
        if !value.is_finite() {
            return Err(NumericsError::InvalidArgument {
                name,
                value,
                reason: "must be finite",
            });
        }
    }
    if !(rtol.is_finite() && rtol > 0.0) {
        return Err(NumericsError::InvalidArgument {
            name: "rtol",
            value: rtol,
            reason: "must be finite and > 0",
        });
    }
    if !(atol.is_finite() && atol >= 0.0) {
        return Err(NumericsError::InvalidArgument {
            name: "atol",
            value: atol,
            reason: "must be finite and >= 0",
        });
    }
    Ok(())
}

#[allow(clippy::many_single_char_names)] // x, y, h and k follow the textbook notation
pub(crate) fn integrate_limited<const N: usize>(
    f: &dyn Fn(f64, &[f64; N]) -> [f64; N],
    x0: f64,
    y0: [f64; N],
    x1: f64,
    rtol: f64,
    atol: f64,
    max_steps: usize,
) -> Result<[f64; N], NumericsError> {
    check_arguments(x0, x1, rtol, atol)?;
    let mut x = x0;
    let mut y = y0;
    // The first trial step is the whole interval; the controller reduces it as needed.
    let mut h = x1 - x0;
    let mut k1 = f(x, &y);
    for _ in 0..max_steps {
        // Exact: the last step sets x to x1.
        #[allow(clippy::float_cmp)]
        if x == x1 {
            return Ok(y);
        }
        // Do not step past the end.
        if (x + h - x1) * h > 0.0 {
            h = x1 - x;
        }
        let k2 = f(x + C2 * h, &combine(&y, h, &[(A21, &k1)]));
        let k3 = f(x + C3 * h, &combine(&y, h, &[(A31, &k1), (A32, &k2)]));
        let k4 = f(
            x + C4 * h,
            &combine(&y, h, &[(A41, &k1), (A42, &k2), (A43, &k3)]),
        );
        let k5 = f(
            x + C5 * h,
            &combine(&y, h, &[(A51, &k1), (A52, &k2), (A53, &k3), (A54, &k4)]),
        );
        let k6 = f(
            x + h,
            &combine(
                &y,
                h,
                &[(A61, &k1), (A62, &k2), (A63, &k3), (A64, &k4), (A65, &k5)],
            ),
        );
        let y_new = combine(
            &y,
            h,
            &[(B1, &k1), (B3, &k3), (B4, &k4), (B5, &k5), (B6, &k6)],
        );
        let k7 = f(x + h, &y_new);
        let err_vec = combine(
            &[0.0; N],
            h,
            &[
                (E1, &k1),
                (E3, &k3),
                (E4, &k4),
                (E5, &k5),
                (E6, &k6),
                (E7, &k7),
            ],
        );
        #[allow(clippy::cast_precision_loss)] // N is a small array length
        let err = (err_vec
            .iter()
            .zip(y.iter().zip(&y_new))
            .map(|(e, (a, b))| {
                let scale = atol + rtol * a.abs().max(b.abs());
                (e / scale).powi(2)
            })
            .sum::<f64>()
            / N as f64)
            .sqrt();
        // NaN (from a non-finite trial) counts as a failed step.
        if err <= 1.0 {
            x = if (x + h - x1) * h >= 0.0 { x1 } else { x + h };
            y = y_new;
            k1 = k7;
        }
        // f64::max and min ignore a NaN argument, so a NaN error gives the smallest factor;
        // f64::clamp would return NaN.
        #[allow(clippy::manual_clamp)]
        let factor = (0.9 * err.powf(-0.2)).max(0.2).min(5.0);
        h *= factor;
    }
    Err(NumericsError::NoConvergence {
        method: "Dormand-Prince integration",
        iterations: max_steps,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// y′ = y. The tests share this one function, so they share one instantiation of the
    /// generic integrator.
    #[allow(clippy::trivially_copy_pass_by_ref)] // the signature is fixed by `integrate`
    fn growth(_: f64, y: &[f64; 1]) -> [f64; 1] {
        [y[0]]
    }

    /// y′ = y, y(0) = 1, so y(x) = eˣ.
    #[test]
    fn exponential_growth() {
        let y = integrate(growth, 0.0, [1.0], 5.0, 1.0e-12, 0.0).unwrap();
        let exact = 5.0_f64.exp();
        assert!((y[0] - exact).abs() / exact < 1.0e-10, "{}", y[0]);
    }

    /// Backward integration of y′ = y from x = 2 to x = 0.
    #[test]
    fn backward_integration() {
        let y = integrate(growth, 2.0, [2.0_f64.exp()], 0.0, 1.0e-12, 0.0).unwrap();
        assert!((y[0] - 1.0).abs() < 1.0e-10, "{}", y[0]);
    }

    /// y″ = −y, y(0) = 0, y′(0) = 1, so y = sin x and y′ = cos x, over about 16 periods.
    #[test]
    fn harmonic_oscillator() {
        let x1 = 100.0;
        let y = integrate(
            |_, y: &[f64; 2]| [y[1], -y[0]],
            0.0,
            [0.0, 1.0],
            x1,
            1.0e-12,
            1.0e-12,
        )
        .unwrap();
        assert!((y[0] - x1.sin()).abs() < 1.0e-10, "{}", y[0]);
        assert!((y[1] - x1.cos()).abs() < 1.0e-10, "{}", y[1]);
    }

    /// y′ = x², a non-autonomous equation: y(3) = 9 from y(0) = 0. The order-5 rule is exact
    /// for this polynomial.
    #[test]
    fn non_autonomous() {
        let y = integrate(|x, _: &[f64; 1]| [x * x], 0.0, [0.0], 3.0, 1.0e-10, 0.0).unwrap();
        assert!((y[0] - 9.0).abs() < 1.0e-12, "{}", y[0]);
    }

    #[test]
    fn zero_length_interval() {
        let y = integrate(growth, 1.0, [3.0], 1.0, 1.0e-10, 0.0).unwrap();
        assert!((y[0] - 3.0).abs() < f64::EPSILON);
    }

    /// y′ = y², y(0) = 1 has the solution 1/(1 − x), which is singular at x = 1.
    #[test]
    fn singularity_does_not_converge() {
        let r = integrate_limited(
            &|_, y: &[f64; 1]| [y[0] * y[0]],
            0.0,
            [1.0],
            2.0,
            1.0e-10,
            0.0,
            10_000,
        );
        assert_eq!(
            r,
            Err(NumericsError::NoConvergence {
                method: "Dormand-Prince integration",
                iterations: 10_000
            })
        );
    }

    #[test]
    fn bad_arguments() {
        let f = growth;
        let bad = |r: Result<[f64; 1], NumericsError>, name: &str| {
            assert!(
                matches!(r, Err(NumericsError::InvalidArgument { name: n, .. }) if n == name),
                "{r:?}"
            );
        };
        bad(integrate(f, f64::NAN, [1.0], 1.0, 1.0e-8, 0.0), "x0");
        bad(integrate(f, 0.0, [1.0], f64::INFINITY, 1.0e-8, 0.0), "x1");
        bad(integrate(f, 0.0, [1.0], 1.0, 0.0, 0.0), "rtol");
        bad(integrate(f, 0.0, [1.0], 1.0, f64::NAN, 0.0), "rtol");
        bad(integrate(f, 0.0, [1.0], 1.0, 1.0e-8, -1.0), "atol");
        bad(integrate(f, 0.0, [1.0], 1.0, 1.0e-8, f64::INFINITY), "atol");
    }
}
