//! Statistical spin distribution.

use nuc_core::Spin;

/// Fraction of levels with spin J, for spin cut-off parameter σ² (dimensionless):
///
/// R(J) = (2J + 1) / (2σ²) · exp(−(J + ½)² / (2σ²))
///
/// T. Ericson, Adv. Phys. 9 (1960) 425; A. Gilbert and A. G. W. Cameron, Can. J. Phys. 43 (1965)
/// 1446. For large σ², the sum over all J of one kind (integer or half-integer) is 1.
///
/// `sigma2` must be > 0; the models check this when they are built.
pub fn spin_distribution(j: Spin, sigma2: f64) -> f64 {
    let x = j.as_f64() + 0.5;
    (2.0 * x) / (2.0 * sigma2) * (-x * x / (2.0 * sigma2)).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sum(half_integer: bool, sigma2: f64) -> f64 {
        let start = u32::from(half_integer);
        (0..400)
            .map(|k| spin_distribution(Spin::from_two_j(start + 2 * k), sigma2))
            .sum()
    }

    /// The sum over J is a quadrature of ∫₀^∞ x/σ² exp(−x²/2σ²) dx = 1 with x = J + ½.
    /// Euler–Maclaurin formula (Abramowitz & Stegun, ch. 23, with f(0) = 0 and f′(0) = 1/σ²) gives
    /// - integer J (midpoint nodes x = ½, 3/2, …): Σ = 1 + 1/(24σ²) + O(σ⁻⁴);
    /// - half-integer J (nodes x = 1, 2, …):        Σ = 1 − 1/(12σ²) + O(σ⁻⁴).
    ///
    /// The O(σ⁻⁴) term is about 3/(720 σ⁴) ≈ 4·10⁻⁵ at σ² = 10, so the tolerance is 1·10⁻⁴.
    #[test]
    fn normalisation_follows_euler_maclaurin() {
        for sigma2 in [10.0, 20.0, 50.0] {
            let even = sum(false, sigma2);
            let odd = sum(true, sigma2);
            assert!(
                (even - (1.0 + 1.0 / (24.0 * sigma2))).abs() < 1.0e-4,
                "{sigma2} {even}"
            );
            assert!(
                (odd - (1.0 - 1.0 / (12.0 * sigma2))).abs() < 1.0e-4,
                "{sigma2} {odd}"
            );
        }
    }

    /// The most probable spin is near J = σ − ½: dR/dx = 0 at x = J + ½ = σ (Ericson 1960).
    #[test]
    fn maximum_near_sigma() {
        let sigma2: f64 = 25.0; // σ = 5, maximum at J = 4.5; nearest integer J are 4 and 5
        let r = |j| spin_distribution(Spin::integer(j), sigma2);
        assert!(r(4) > r(3) && r(4) > r(6));
        assert!(r(5) > r(3) && r(5) > r(6));
        assert!(spin_distribution(Spin::from_two_j(9), sigma2) > r(4)); // J = 9/2 is the peak
    }
}
