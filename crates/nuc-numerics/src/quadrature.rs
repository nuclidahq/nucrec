//! Gauss–Legendre quadrature.

use crate::legendre::legendre_pair;
use std::num::NonZeroUsize;

/// An n-point Gauss–Legendre rule on [−1, 1]. It integrates polynomials of degree up to
/// 2n − 1 exactly (DLMF 3.5.17 and 3.5.19).
#[derive(Debug, Clone, PartialEq)]
pub struct GaussLegendre {
    nodes: Vec<f64>,
    weights: Vec<f64>,
}

impl GaussLegendre {
    /// The n-point rule. The nodes are the zeros of Pₙ, found by Newton's method from the
    /// estimate cos(π(i − ¼)/(n + ½)) (DLMF 18.16.6); the weights are
    /// 2 / ((1 − x²) Pₙ′(x)²) (DLMF 3.5.19). Nodes are in increasing order.
    pub fn new(n: NonZeroUsize) -> Self {
        let n = n.get();
        #[allow(clippy::cast_precision_loss)] // n is a small count
        let nf = n as f64;
        let degree = u32::try_from(n).unwrap_or(u32::MAX);
        let mut nodes = Vec::with_capacity(n);
        let mut weights = Vec::with_capacity(n);
        for i in 1..=n {
            #[allow(clippy::cast_precision_loss)]
            let mut x = (std::f64::consts::PI * (i as f64 - 0.25) / (nf + 0.5)).cos();
            let mut derivative = 0.0;
            // Newton's method converges quadratically from this estimate; 100 steps is a
            // safety bound, never reached.
            for _ in 0..100 {
                let (p, prev) = legendre_pair(degree, x);
                // Pₙ′ = n (x Pₙ − Pₙ₋₁) / (x² − 1) (DLMF 18.9.18).
                derivative = nf * (x * p - prev) / (x * x - 1.0);
                let step = p / derivative;
                x -= step;
                if step.abs() <= 1.0e-16 {
                    break;
                }
            }
            nodes.push(-x);
            weights.push(2.0 / ((1.0 - x * x) * derivative * derivative));
        }
        Self { nodes, weights }
    }

    /// The nodes on [−1, 1], in increasing order.
    pub fn nodes(&self) -> &[f64] {
        &self.nodes
    }

    /// The weights, in the order of the nodes.
    pub fn weights(&self) -> &[f64] {
        &self.weights
    }

    /// ∫ₐᵇ f(x) dx with the rule mapped linearly onto [a, b].
    pub fn integrate<F: Fn(f64) -> f64>(&self, f: F, a: f64, b: f64) -> f64 {
        let half = 0.5 * (b - a);
        let mid = a.midpoint(b);
        let sum: f64 = self
            .nodes
            .iter()
            .zip(&self.weights)
            .map(|(&x, &w)| w * f(mid + half * x))
            .sum();
        half * sum
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // exact values (zeros, exact rules) are compared exactly
mod tests {
    use super::*;

    fn rule(n: usize) -> GaussLegendre {
        GaussLegendre::new(NonZeroUsize::new(n).unwrap())
    }

    /// Abramowitz and Stegun, Table 25.4: n = 1: x = 0, w = 2; n = 2: x = ±1/√3, w = 1;
    /// n = 3: x = 0, ±√(3/5), w = 8/9, 5/9.
    #[test]
    fn low_order_rules() {
        assert_eq!(rule(1).nodes(), [0.0]);
        assert_eq!(rule(1).weights(), [2.0]);
        let r2 = rule(2);
        let x = 1.0 / 3.0_f64.sqrt();
        for (a, e) in r2.nodes().iter().zip([-x, x]) {
            assert!((a - e).abs() < 1.0e-15);
        }
        for w in r2.weights() {
            assert!((w - 1.0).abs() < 1.0e-15);
        }
        let r3 = rule(3);
        let x = 0.6_f64.sqrt();
        for (a, e) in r3.nodes().iter().zip([-x, 0.0, x]) {
            assert!((a - e).abs() < 1.0e-15);
        }
        for (a, e) in r3.weights().iter().zip([5.0 / 9.0, 8.0 / 9.0, 5.0 / 9.0]) {
            assert!((a - e).abs() < 1.0e-15);
        }
    }

    /// A & S Table 25.4, n = 5: x = 0.906 179 845 938 664, w = 0.236 926 885 056 189.
    #[test]
    fn five_point_rule() {
        let r = rule(5);
        assert!((r.nodes()[4] - 0.906_179_845_938_664).abs() < 1.0e-15);
        assert!((r.weights()[4] - 0.236_926_885_056_189).abs() < 1.0e-15);
    }

    /// Exact for xᵏ, k ≤ 2n − 1: ∫₋₁¹ xᵏ dx = 2/(k+1) for even k, 0 for odd k. Also: the
    /// weights sum to 2, the nodes are increasing and symmetric.
    #[test]
    fn exact_for_polynomials() {
        for n in [1, 2, 4, 7, 16, 40] {
            let r = rule(n);
            assert!(r.nodes().windows(2).all(|w| w[0] < w[1]));
            for (a, b) in r.nodes().iter().zip(r.nodes().iter().rev()) {
                assert!((a + b).abs() < 1.0e-15);
            }
            assert!((r.weights().iter().sum::<f64>() - 2.0).abs() < 1.0e-14);
            for k in 0..2 * i32::try_from(n).unwrap() {
                let expected = if k % 2 == 0 {
                    2.0 / f64::from(k + 1)
                } else {
                    0.0
                };
                let integral = r.integrate(|x| x.powi(k), -1.0, 1.0);
                assert!((integral - expected).abs() < 1.0e-14, "n {n}, k {k}");
            }
        }
    }

    /// Mapping to [a, b]: ∫₀^π sin x dx = 2 and ∫₁² dx/x = ln 2 converge with n.
    #[test]
    fn mapped_interval() {
        let r = rule(20);
        assert!((r.integrate(f64::sin, 0.0, std::f64::consts::PI) - 2.0).abs() < 1.0e-14);
        assert!((r.integrate(|x| 1.0 / x, 1.0, 2.0) - 2.0_f64.ln()).abs() < 1.0e-14);
    }

    /// A large rule still has accurate weights: their sum is 2, and ∫₋₁¹ eˣ dx = e − 1/e.
    #[test]
    fn large_rule() {
        let r = rule(500);
        assert!((r.weights().iter().sum::<f64>() - 2.0).abs() < 1.0e-12);
        let e = std::f64::consts::E;
        assert!((r.integrate(f64::exp, -1.0, 1.0) - (e - 1.0 / e)).abs() < 1.0e-12);
    }
}
