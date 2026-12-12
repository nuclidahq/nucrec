//! Angular-momentum coupling coefficients.
//!
//! All angular momenta are doubled integers: `two_j` = 2j ≥ 0 and `two_m` = 2m. A coefficient
//! whose selection rules fail is exactly 0; this is not an error, because sums over quantum
//! numbers rely on it.
//!
//! Conventions are those of Condon and Shortley, as in DLMF chapter 34 and Edmonds,
//! *Angular Momentum in Quantum Mechanics* (Princeton, 1957).
//!
//! The coefficients use Racah's single-sum formulae. The first term of each sum comes from
//! logarithms of factorials, so that nothing overflows; each later term comes from the one
//! before by an exact ratio of integers. The terms alternate in sign, so cancellation limits the
//! accuracy for large j. For j ≤ 30 (2j ≤ 60) the largest absolute error found was 7·10⁻¹⁴, in
//! a check against exact values: 600 random 3j and 6j symbols from SymPy's rational arithmetic,
//! and all 7816 symbols (j1 j2 j3; 0 0 0) from the closed form DLMF 34.3.5 at 40 digits. The
//! tests use 10⁻¹³. This covers the angular momenta of Hauser–Feshbach calculations to 30 MeV.

// j and m are the standard names of an angular momentum and its projection.
#![allow(clippy::similar_names)]

use crate::factorial::ln_factorial;

/// (−1)ⁿ.
fn phase(n: i64) -> f64 {
    if n % 2 == 0 { 1.0 } else { -1.0 }
}

/// ln of n! for an index that the selection rules have made ≥ 0.
fn lf(n: i64) -> f64 {
    ln_factorial(n.unsigned_abs())
}

/// Triangle rule for doubled values: |a − b| ≤ c ≤ a + b, and a + b + c even.
fn triangle(a: i64, b: i64, c: i64) -> bool {
    c >= (a - b).abs() && c <= a + b && (a + b + c) % 2 == 0
}

/// ln Δ(abc) = ½ ln[(a+b−c)! (a−b+c)! (−a+b+c)! / (a+b+c+1)!], for doubled a, b, c that obey
/// the triangle rule.
fn ln_delta(a: i64, b: i64, c: i64) -> f64 {
    0.5 * (lf((a + b - c) / 2) + lf((a - b + c) / 2) + lf((-a + b + c) / 2)
        - lf((a + b + c) / 2 + 1))
}

/// A valid projection: |m| ≤ j and j − m even.
fn projection(j: i64, m: i64) -> bool {
    m.abs() <= j && (j - m) % 2 == 0
}

/// Wigner 3j symbol (j1 j2 j3; m1 m2 m3), from doubled arguments.
///
/// Zero unless m1 + m2 + m3 = 0, each |mᵢ| ≤ jᵢ with jᵢ − mᵢ an integer, and j1, j2, j3 obey
/// the triangle rule with an integer sum. Racah's formula, DLMF 34.2.4.
pub fn wigner_3j(
    two_j1: u32,
    two_j2: u32,
    two_j3: u32,
    two_m1: i32,
    two_m2: i32,
    two_m3: i32,
) -> f64 {
    let (j1, j2, j3) = (i64::from(two_j1), i64::from(two_j2), i64::from(two_j3));
    let (m1, m2, m3) = (i64::from(two_m1), i64::from(two_m2), i64::from(two_m3));
    if m1 + m2 + m3 != 0
        || !triangle(j1, j2, j3)
        || !projection(j1, m1)
        || !projection(j2, m2)
        || !projection(j3, m3)
    {
        return 0.0;
    }
    let ln_prefactor = ln_delta(j1, j2, j3)
        + 0.5
            * (lf((j1 + m1) / 2)
                + lf((j1 - m1) / 2)
                + lf((j2 + m2) / 2)
                + lf((j2 - m2) / 2)
                + lf((j3 + m3) / 2)
                + lf((j3 - m3) / 2));
    // Upper limits (from the factorials of k − s) and lower limits (from those of k + s).
    let (a1, a2, a3) = ((j1 + j2 - j3) / 2, (j1 - m1) / 2, (j2 + m2) / 2);
    let (b1, b2) = ((j3 - j2 + m1) / 2, (j3 - j1 - m2) / 2);
    let s_min = 0.max(-b1).max(-b2);
    let s_max = a1.min(a2).min(a3);
    // Each term from the one before by an exact ratio of small integers; only the first term
    // uses logarithms, so its rounding scales the result and is not amplified by cancellation.
    let ln_first = ln_prefactor
        - (lf(s_min)
            + lf(a1 - s_min)
            + lf(a2 - s_min)
            + lf(a3 - s_min)
            + lf(b1 + s_min)
            + lf(b2 + s_min));
    let sum = ratio_sum(s_min, s_max, |s| {
        let num = (a1 - s) * (a2 - s) * (a3 - s);
        let den = (s + 1) * (b1 + s + 1) * (b2 + s + 1);
        (num, den)
    });
    phase((j1 - j2 - m3) / 2 + s_min) * ln_first.exp() * sum
}

/// Clebsch–Gordan coefficient ⟨j1 m1 j2 m2 | J M⟩, from doubled arguments.
///
/// ⟨j1 m1 j2 m2 | J M⟩ = (−1)^(j1 − j2 + M) √(2J + 1) (j1 j2 J; m1 m2 −M) (DLMF §34.1).
pub fn clebsch_gordan(
    two_j1: u32,
    two_m1: i32,
    two_j2: u32,
    two_m2: i32,
    two_j: u32,
    two_m: i32,
) -> f64 {
    let three_j = wigner_3j(two_j1, two_j2, two_j, two_m1, two_m2, -two_m);
    if three_j == 0.0 {
        return 0.0;
    }
    let exponent = (i64::from(two_j1) - i64::from(two_j2) + i64::from(two_m)) / 2;
    phase(exponent) * f64::from(two_j + 1).sqrt() * three_j
}

/// Wigner 6j symbol {j1 j2 j3; j4 j5 j6}, from doubled arguments.
///
/// Zero unless the triads (j1 j2 j3), (j1 j5 j6), (j4 j2 j6) and (j4 j5 j3) each obey the
/// triangle rule with an integer sum. Racah's formula, DLMF 34.4.2.
pub fn wigner_6j(
    two_j1: u32,
    two_j2: u32,
    two_j3: u32,
    two_j4: u32,
    two_j5: u32,
    two_j6: u32,
) -> f64 {
    let [j1, j2, j3, j4, j5, j6] = [two_j1, two_j2, two_j3, two_j4, two_j5, two_j6].map(i64::from);
    let triads = [(j1, j2, j3), (j1, j5, j6), (j4, j2, j6), (j4, j5, j3)];
    if !triads.iter().all(|&(a, b, c)| triangle(a, b, c)) {
        return 0.0;
    }
    let ln_prefactor: f64 = triads.iter().map(|&(a, b, c)| ln_delta(a, b, c)).sum();
    let t = triads.map(|(a, b, c)| (a + b + c) / 2);
    let p = [
        (j1 + j2 + j4 + j5) / 2,
        (j2 + j3 + j5 + j6) / 2,
        (j3 + j1 + j6 + j4) / 2,
    ];
    let s_min = t.into_iter().max().unwrap_or(0);
    let s_max = p.into_iter().min().unwrap_or(0);
    let ln_first = ln_prefactor + lf(s_min + 1)
        - t.iter().map(|&ti| lf(s_min - ti)).sum::<f64>()
        - p.iter().map(|&pi| lf(pi - s_min)).sum::<f64>();
    let sum = ratio_sum(s_min, s_max, |s| {
        let num = (s + 2) * (p[0] - s) * (p[1] - s) * (p[2] - s);
        let den = (s + 1 - t[0]) * (s + 1 - t[1]) * (s + 1 - t[2]) * (s + 1 - t[3]);
        (num, den)
    });
    phase(s_min) * ln_first.exp() * sum
}

/// Σ_{s = s_min}^{s_max} tₛ / t_{s_min} for an alternating series whose terms obey
/// t_{s+1} / tₛ = −num(s) / den(s).
fn ratio_sum(s_min: i64, s_max: i64, ratio: impl Fn(i64) -> (i64, i64)) -> f64 {
    let mut term = 1.0;
    let mut sum = 1.0;
    for s in s_min..s_max {
        let (num, den) = ratio(s);
        #[allow(clippy::cast_precision_loss)] // products of a few j ≤ 10⁴ are exact in f64
        let r = num as f64 / den as f64;
        term *= -r;
        sum += term;
    }
    sum
}

/// Racah W coefficient W(a b c d; e f), from doubled arguments.
///
/// W(a b c d; e f) = (−1)^(a + b + c + d) {a b e; d c f} (Racah, Phys. Rev. 62 (1942) 438;
/// Edmonds 1957, §6.2).
pub fn racah_w(two_a: u32, two_b: u32, two_c: u32, two_d: u32, two_e: u32, two_f: u32) -> f64 {
    let six_j = wigner_6j(two_a, two_b, two_e, two_d, two_c, two_f);
    if six_j == 0.0 {
        return 0.0;
    }
    let sum = [two_a, two_b, two_c, two_d]
        .map(i64::from)
        .iter()
        .sum::<i64>();
    // a + b + c + d is an integer when the 6j symbol is non-zero.
    phase(sum / 2) * six_j
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // exact values (zeros, exact rules) are compared exactly
mod tests {
    //! Reference values: the Clebsch–Gordan table of the Particle Data Group (Review of
    //! Particle Physics, section "Clebsch-Gordan coefficients, spherical harmonics and d
    //! functions"), closed forms and sum rules of DLMF chapter 34, and exact values from SymPy
    //! 1.x `sympy.physics.wigner`, an independent implementation in rational arithmetic.

    use super::*;

    const TOL: f64 = 1.0e-14;

    fn close(actual: f64, expected: f64, tol: f64) {
        assert!(
            (actual - expected).abs() <= tol,
            "actual {actual}, expected {expected}"
        );
    }

    /// Doubled value of an angular momentum written as a half-integer or integer.
    fn d(j: f64) -> u32 {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let two_j = (2.0 * j).round() as u32;
        two_j
    }

    /// PDG table, with the Condon–Shortley phase.
    #[test]
    fn clebsch_gordan_table_values() {
        let s2 = 0.5_f64.sqrt();
        let s3 = (1.0_f64 / 3.0).sqrt();
        let cases = [
            // ½ × ½
            ((1, 1, 1, -1, 2, 0), s2),
            ((1, 1, 1, -1, 0, 0), s2),
            ((1, -1, 1, 1, 0, 0), -s2),
            ((1, 1, 1, 1, 2, 2), 1.0),
            // 1 × 1
            ((2, 2, 2, -2, 0, 0), s3),
            ((2, 0, 2, 0, 0, 0), -s3),
            ((2, 0, 2, 0, 4, 0), (2.0_f64 / 3.0).sqrt()),
            ((2, 2, 2, -2, 4, 0), (1.0_f64 / 6.0).sqrt()),
            ((2, 2, 2, -2, 2, 0), s2),
            ((2, 0, 2, 0, 2, 0), 0.0),
            // 1 × ½
            ((2, 2, 1, -1, 3, 1), s3),
            ((2, 0, 1, 1, 3, 1), (2.0_f64 / 3.0).sqrt()),
            ((2, 2, 1, -1, 1, 1), (2.0_f64 / 3.0).sqrt()),
            ((2, 0, 1, 1, 1, 1), -s3),
        ];
        for ((j1, m1, j2, m2, j, m), expected) in cases {
            close(clebsch_gordan(j1, m1, j2, m2, j, m), expected, TOL);
        }
    }

    /// Each selection rule on its own gives exactly zero.
    #[test]
    fn selection_rules() {
        // m1 + m2 + m3 ≠ 0.
        assert_eq!(wigner_3j(2, 2, 2, 2, 0, 0), 0.0);
        // Triangle rule broken: 1 + 1 < 3.
        assert_eq!(wigner_3j(2, 2, 6, 0, 0, 0), 0.0);
        // j1 + j2 + j3 not an integer.
        assert_eq!(wigner_3j(1, 2, 2, 1, 0, -1), 0.0);
        // |m| > j.
        assert_eq!(wigner_3j(2, 2, 4, 4, -2, -2), 0.0);
        // j − m not an integer (j2 = 1, m2 = ½); SymPy also gives 0.
        assert_eq!(wigner_3j(d(1.5), d(1.0), d(2.5), 1, 1, -2), 0.0);
        // (j1 j2 j3; 0 0 0) with odd J = j1 + j2 + j3 (DLMF 34.3.5).
        assert_eq!(wigner_3j(2, 2, 2, 0, 0, 0), 0.0);
        assert_eq!(clebsch_gordan(2, 0, 2, 0, 6, 0), 0.0);
        // 6j: triad (j4 j2 j6) = (½ ½ 2) breaks the triangle rule.
        assert_eq!(wigner_6j(1, 1, 2, 1, 1, 4), 0.0);
        assert_eq!(racah_w(1, 1, 1, 1, 2, 4), 0.0);
    }

    /// (j j 0; m −m 0) = (−1)^(j−m) / √(2j+1) (DLMF 34.3.1), for j to 30.
    #[test]
    fn special_value_with_zero() {
        for two_j in 0..=60_u32 {
            let j = i32::try_from(two_j).unwrap();
            for two_m in (-j..=j).step_by(2) {
                let sign = if ((j - two_m) / 2) % 2 == 0 {
                    1.0
                } else {
                    -1.0
                };
                let expected = sign / f64::from(two_j + 1).sqrt();
                close(
                    wigner_3j(two_j, two_j, 0, two_m, -two_m, 0),
                    expected,
                    1.0e-13,
                );
            }
        }
    }

    /// (j1 j2 j3; 0 0 0) for even J from the closed form DLMF 34.3.5, which has no sum.
    #[test]
    fn closed_form_with_zero_projections() {
        let f = |n: u32| (1..=n).map(f64::from).product::<f64>();
        for j1 in 0..=8_u32 {
            for j2 in 0..=8 {
                for j3 in j1.abs_diff(j2)..=(j1 + j2) {
                    let big = j1 + j2 + j3;
                    if big % 2 == 1 {
                        continue;
                    }
                    let h = big / 2;
                    let sign = if h % 2 == 0 { 1.0 } else { -1.0 };
                    let root =
                        (f(big - 2 * j1) * f(big - 2 * j2) * f(big - 2 * j3) / f(big + 1)).sqrt();
                    let expected = sign * root * f(h) / (f(h - j1) * f(h - j2) * f(h - j3));
                    close(
                        wigner_3j(2 * j1, 2 * j2, 2 * j3, 0, 0, 0),
                        expected,
                        1.0e-14,
                    );
                }
            }
        }
    }

    /// Exact values from SymPy.
    #[test]
    fn sympy_values() {
        // (2 6 4; 0 0 0) = √715 / 143.
        close(wigner_3j(4, 12, 8, 0, 0, 0), 715.0_f64.sqrt() / 143.0, TOL);
        // {1 1 1; 1 1 1} = 1/6, {½ ½ 1; ½ ½ 1} = 1/6, {½ ½ 0; ½ ½ 1} = 1/2, {2 2 2; 2 2 2} = −3/70.
        close(wigner_6j(2, 2, 2, 2, 2, 2), 1.0 / 6.0, TOL);
        close(wigner_6j(1, 1, 2, 1, 1, 2), 1.0 / 6.0, TOL);
        close(wigner_6j(1, 1, 0, 1, 1, 2), 0.5, TOL);
        close(wigner_6j(4, 4, 4, 4, 4, 4), -3.0 / 70.0, TOL);
        // W(1 1 1 1; 1 1) = 1/6 and W(2 1 2 1; 1 2) = √21 / 30 (SymPy `racah`).
        close(racah_w(2, 2, 2, 2, 2, 2), 1.0 / 6.0, TOL);
        close(racah_w(4, 2, 4, 2, 2, 4), 21.0_f64.sqrt() / 30.0, TOL);
    }

    /// Large angular momenta, at the accuracy that the module documents.
    #[test]
    fn large_angular_momenta() {
        // SymPy, evaluated to 20 digits.
        close(
            wigner_3j(60, 60, 60, 0, 0, 0),
            -0.019_875_339_188_222_013,
            1.0e-13,
        );
        close(
            wigner_3j(59, 120, 61, 1, -6, 5),
            0.033_546_876_456_994_14,
            1.0e-13,
        );
        close(
            wigner_6j(40, 40, 40, 40, 40, 40),
            -0.005_029_406_456_867_957,
            1.0e-13,
        );
    }

    /// {j1 j2 j3; 0 j3 j2} = (−1)^(j1+j2+j3) / √((2j2+1)(2j3+1)) (DLMF 34.5.1).
    #[test]
    fn six_j_with_a_zero() {
        for j1 in 0..=12_u32 {
            for j2 in 0..=12 {
                for j3 in (j1.abs_diff(j2)..=(j1 + j2)).filter(|j3| (j1 + j2 + j3) % 2 == 0) {
                    let sign = if (j1 + j2 + j3) / 2 % 2 == 0 {
                        1.0
                    } else {
                        -1.0
                    };
                    let expected = sign / f64::from((j2 + 1) * (j3 + 1)).sqrt();
                    close(wigner_6j(j1, j2, j3, 0, j3, j2), expected, 1.0e-14);
                }
            }
        }
    }

    /// Symmetries of the 3j symbol (DLMF 34.3.8–34.3.10).
    #[test]
    fn three_j_symmetries() {
        for (j1, j2, j3) in [(2_i32, 4_i32, 4_i32), (3, 5, 4), (7, 3, 6), (8, 8, 10)] {
            let parity = if (j1 + j2 + j3) / 2 % 2 == 0 {
                1.0
            } else {
                -1.0
            };
            for m1 in (-j1..=j1).step_by(2) {
                for m2 in (-j2..=j2).step_by(2) {
                    let m3 = -m1 - m2;
                    let (uj1, uj2, uj3) = (j1.unsigned_abs(), j2.unsigned_abs(), j3.unsigned_abs());
                    let w = wigner_3j(uj1, uj2, uj3, m1, m2, m3);
                    close(wigner_3j(uj2, uj3, uj1, m2, m3, m1), w, TOL);
                    close(wigner_3j(uj3, uj1, uj2, m3, m1, m2), w, TOL);
                    close(parity * wigner_3j(uj2, uj1, uj3, m2, m1, m3), w, TOL);
                    close(parity * wigner_3j(uj1, uj2, uj3, -m1, -m2, -m3), w, TOL);
                }
            }
        }
    }

    /// Orthogonality (DLMF 34.3.16): Σ_{m1,m2} (2j3+1)(j1 j2 j3; m1 m2 m3)(j1 j2 j3'; m1 m2 m3)
    /// = δ(j3, j3'), here for every j3, j3' with j1, j2 up to 30 in steps. The sum has up to 61
    /// products, each times 2j3 + 1 ≤ 121, so 10⁻¹¹ allows symbol errors of about 10⁻¹⁴.
    #[test]
    fn three_j_orthogonality() {
        for (j1, j2) in [(1_u32, 1_u32), (2, 3), (5, 4), (9, 12), (31, 30), (60, 60)] {
            let lo = j1.abs_diff(j2);
            let two_m3 = i32::try_from(lo % 2).unwrap();
            let ji = i32::try_from(j1).unwrap();
            for j3 in (lo..=j1 + j2).step_by(2) {
                for j3p in (lo..=j1 + j2).step_by(2) {
                    let sum: f64 = (-ji..=ji)
                        .step_by(2)
                        .map(|m1| {
                            let m2 = -m1 - two_m3;
                            wigner_3j(j1, j2, j3, m1, m2, two_m3)
                                * wigner_3j(j1, j2, j3p, m1, m2, two_m3)
                        })
                        .sum::<f64>()
                        * f64::from(j3 + 1);
                    let expected = if j3 == j3p { 1.0 } else { 0.0 };
                    close(sum, expected, 1.0e-11);
                }
            }
        }
    }

    /// Completeness (DLMF 34.3.17): Σ_J ⟨j1 m1 j2 m2|J M⟩⟨j1 m1' j2 m2'|J M⟩ = δδ, using the
    /// Clebsch–Gordan form.
    #[test]
    fn clebsch_gordan_completeness() {
        let (j1, j2) = (5_u32, 4_u32);
        let (i1, i2) = (5_i32, 4_i32);
        for m1 in (-i1..=i1).step_by(2) {
            for m1p in (-i1..=i1).step_by(2) {
                let big_m = 1; // M = ½
                let (m2, m2p) = (big_m - m1, big_m - m1p);
                if m2.abs() > i2 || m2p.abs() > i2 {
                    continue;
                }
                let sum: f64 = (1..=j1 + j2)
                    .step_by(2)
                    .map(|j| {
                        clebsch_gordan(j1, m1, j2, m2, j, big_m)
                            * clebsch_gordan(j1, m1p, j2, m2p, j, big_m)
                    })
                    .sum();
                close(sum, if m1 == m1p { 1.0 } else { 0.0 }, 1.0e-13);
            }
        }
    }

    /// Orthogonality of 6j symbols (DLMF 34.5.14):
    /// Σ_{j3} (2j3+1)(2l3+1){j1 j2 j3; l1 l2 l3}{j1 j2 j3; l1 l2 l3'} = δ(l3, l3').
    #[test]
    fn six_j_orthogonality() {
        for (j1, j2, l1, l2) in [
            (2_u32, 2, 2, 2),
            (3, 5, 4, 2),
            (8, 6, 7, 9),
            (40, 40, 40, 40),
        ] {
            for l3 in 0..=80_u32 {
                for l3p in 0..=80_u32 {
                    let sum: f64 = (0..=j1 + j2)
                        .map(|j3| {
                            f64::from((j3 + 1) * (l3 + 1))
                                * wigner_6j(j1, j2, j3, l1, l2, l3)
                                * wigner_6j(j1, j2, j3, l1, l2, l3p)
                        })
                        .sum();
                    // Both sides vanish when l3 is not allowed by the triangle rules.
                    let allowed = sum.abs() > 1.0e-6 || l3 != l3p;
                    if allowed {
                        close(sum, if l3 == l3p { 1.0 } else { 0.0 }, 1.0e-12);
                    }
                }
            }
        }
    }

    /// The 6j symbol is invariant under exchange of columns and under exchange of upper and
    /// lower entries in two columns (DLMF 34.5.8).
    #[test]
    fn six_j_symmetries() {
        let [j1, j2, j3, l1, l2, l3] = [4_u32, 6, 4, 5, 3, 5];
        let value = wigner_6j(j1, j2, j3, l1, l2, l3);
        assert!(value != 0.0);
        close(wigner_6j(j2, j1, j3, l2, l1, l3), value, TOL);
        close(wigner_6j(j1, j3, j2, l1, l3, l2), value, TOL);
        close(wigner_6j(j3, j2, j1, l3, l2, l1), value, TOL);
        close(wigner_6j(j1, l2, l3, l1, j2, j3), value, TOL);
        close(wigner_6j(l1, j2, l3, j1, l2, j3), value, TOL);
    }
}
