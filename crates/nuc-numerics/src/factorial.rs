//! Natural logarithm of n!, for the coupling coefficients.

/// n! for n = 0..=170 (171! overflows f64). Built at compile time by repeated product; the
/// relative rounding error grows to about 170 · 2⁻⁵³ ≈ 2·10⁻¹⁴ at n = 170.
const FACTORIALS: [f64; 171] = {
    let mut t = [1.0; 171];
    let mut i = 1;
    while i < 171 {
        #[allow(clippy::cast_precision_loss)] // i ≤ 170 is exact in f64
        let x = i as f64;
        t[i] = t[i - 1] * x;
        i += 1;
    }
    t
};

/// ln(n!) for n ≥ 0.
///
/// From the table for n ≤ 170; above, from Stirling's series (DLMF 5.11.1) to the 1/n⁵ term.
/// The first omitted term is 1/(1680 n⁷) < 10⁻¹⁸ for n > 170.
pub(crate) fn ln_factorial(n: u64) -> f64 {
    if let Some(f) = usize::try_from(n).ok().and_then(|i| FACTORIALS.get(i)) {
        return f.ln();
    }
    #[allow(clippy::cast_precision_loss)] // n > 170; relative error 2⁻⁵³ is enough here
    let x = n as f64;
    let inv = 1.0 / x;
    let inv2 = inv * inv;
    x * x.ln() - x
        + 0.5 * (std::f64::consts::TAU * x).ln()
        + inv * (1.0 / 12.0 - inv2 * (1.0 / 360.0 - inv2 / 1260.0))
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // exact values (zeros, exact rules) are compared exactly
mod tests {
    use super::*;

    #[test]
    fn small_values_are_exact() {
        // 0! = 1! = 1, 5! = 120, 10! = 3 628 800.
        assert_eq!(ln_factorial(0), 0.0);
        assert_eq!(ln_factorial(1), 0.0);
        assert!((ln_factorial(5) - 120.0_f64.ln()).abs() < 1.0e-15);
        assert!((ln_factorial(10) - 3_628_800.0_f64.ln()).abs() < 1.0e-14);
    }

    /// ln(n!) − ln((n−1)!) = ln n holds across the switch from table to series.
    #[test]
    fn recurrence_across_the_switch() {
        for n in [100_u64, 170, 171, 172, 500, 10_000] {
            let step = ln_factorial(n) - ln_factorial(n - 1);
            #[allow(clippy::cast_precision_loss)]
            let expected = (n as f64).ln();
            assert!(
                (step - expected).abs() < 1.0e-11,
                "{n}: {step} vs {expected}"
            );
        }
    }

    /// ln(1000!) = ln Γ(1001) = 5912.128 178 488 163 3 (mpmath `loggamma` at 30 digits; the
    /// C library's `lgamma(1001)` agrees).
    #[test]
    fn large_value() {
        assert!((ln_factorial(1000) - 5_912.128_178_488_163).abs() < 1.0e-9);
    }
}
