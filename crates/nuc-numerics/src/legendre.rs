//! Legendre polynomials.

/// Legendre polynomial Pₗ(x), from Bonnet's recurrence
/// (l + 1) Pₗ₊₁ = (2l + 1) x Pₗ − l Pₗ₋₁ (DLMF 18.9.1 with Table 18.9.1), which is stable for
/// |x| ≤ 1.
pub fn legendre(l: u32, x: f64) -> f64 {
    legendre_pair(l, x).0
}

/// (Pₗ(x), Pₗ₋₁(x)), with P₋₁ = 0.
pub(crate) fn legendre_pair(l: u32, x: f64) -> (f64, f64) {
    let (mut p, mut prev) = (1.0, 0.0);
    for k in 0..l {
        let k = f64::from(k);
        let next = ((2.0 * k + 1.0) * x * p - k * prev) / (k + 1.0);
        prev = p;
        p = next;
    }
    (p, prev)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GaussLegendre;
    use std::num::NonZeroUsize;

    /// Explicit forms (DLMF Table 18.3.1 and 18.5.17): P0 = 1, P1 = x, P2 = (3x² − 1)/2,
    /// P3 = (5x³ − 3x)/2, P4 = (35x⁴ − 30x² + 3)/8.
    #[test]
    fn explicit_low_orders() {
        for x in [-1.0_f64, -0.7, -0.2, 0.0, 0.3, 0.9, 1.0] {
            let expected = [
                1.0,
                x,
                (3.0 * x * x - 1.0) / 2.0,
                (5.0 * x * x * x - 3.0 * x) / 2.0,
                (35.0 * x.powi(4) - 30.0 * x * x + 3.0) / 8.0,
            ];
            for (l, e) in (0..).zip(expected) {
                assert!((legendre(l, x) - e).abs() < 1.0e-15, "P{l}({x})");
            }
        }
    }

    /// Pₗ(1) = 1 and Pₗ(−x) = (−1)ˡ Pₗ(x) (DLMF 18.6.1).
    #[test]
    fn end_point_and_parity() {
        for l in 0..=100 {
            assert!((legendre(l, 1.0) - 1.0).abs() < 1.0e-13, "{l}");
            let sign = if l % 2 == 0 { 1.0 } else { -1.0 };
            for x in [0.1, 0.55, 0.99] {
                assert!((legendre(l, -x) - sign * legendre(l, x)).abs() < 1.0e-15);
            }
        }
    }

    /// Orthogonality ∫₋₁¹ Pₗ Pₖ dx = 2/(2l+1) δₗₖ (DLMF 18.2.5 with Table 18.3.1). A 60-point
    /// Gauss–Legendre rule is exact for these polynomials of degree ≤ 80.
    #[test]
    fn orthogonality() {
        let rule = GaussLegendre::new(NonZeroUsize::new(60).unwrap());
        for l in 0..=40 {
            for k in 0..=40 {
                let integral = rule.integrate(|x| legendre(l, x) * legendre(k, x), -1.0, 1.0);
                let expected = if l == k {
                    2.0 / f64::from(2 * l + 1)
                } else {
                    0.0
                };
                assert!((integral - expected).abs() < 1.0e-14, "{l} {k}: {integral}");
            }
        }
    }
}
