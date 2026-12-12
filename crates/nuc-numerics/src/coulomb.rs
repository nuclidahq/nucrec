//! Coulomb wave functions and Coulomb phase shifts.
//!
//! The regular and irregular Coulomb functions F_L(η, ρ) and G_L(η, ρ) solve
//!
//! w″ + (1 − 2η/ρ − L(L+1)/ρ²) w = 0
//!
//! (NIST DLMF 33.2.1). Here η is the Sommerfeld parameter and ρ = kr. The notation and all
//! equation numbers follow NIST DLMF chapter 33, <https://dlmf.nist.gov/33>.
//!
//! # Method
//!
//! [`coulomb_waves`] uses Steed's method (A. R. Barnett, *Comput. Phys. Commun.* 27 (1982)
//! 147; DLMF 33.8):
//!
//! 1. The continued fraction CF1 (DLMF 33.8.1) gives F′/F at a top L, where ρ is inside the
//!    turning point and F > 0. Downward recurrence (DLMF 33.4.3–4) gives F′_L/F_L and the
//!    ratios F_L/F_{L+1} for all L, and the sign of F₀.
//! 2. The continued fraction CF2 (DLMF 33.8.2–3) gives H⁺′/H⁺ = p + iq at L = 0. With the
//!    Wronskian (DLMF 33.2.12) this fixes F₀, F₀′, G₀ and G₀′ (DLMF 33.8.5).
//! 3. Inside the L = 0 turning point (and for ρ < 1) the imaginary part q is too small to
//!    compute from CF2. There, G₀ and G₀′ are found at ρ_m = max(2η, 1) and the differential
//!    equation is integrated inward to ρ with the Dormand–Prince method ([`crate::ode`]).
//!    G is the growing solution in that direction, so the integration is stable. Then
//!    F₀ = 1/(f₀G₀ − G₀′) from the Wronskian, with f₀ = F₀′/F₀.
//! 4. Upward recurrence gives G_L (stable, because G grows with L); F_L follows from the
//!    stored ratios.
//!
//! **Accuracy:** compared with 40-digit `mpmath` values on a grid of 1092 points
//! (−50 ≤ η ≤ 50, 10⁻³ ≤ ρ ≤ 200, L ≤ 20), the measured error is at most 3.2e-12:
//!
//! - inside the turning point of partial wave L, relative to each value (F_L can be 10⁻¹⁰⁰
//!   there, and its relative error stays this small);
//! - outside it, relative to the amplitude √(F² + G²) (or √(F′² + G′²) for the
//!   derivatives), because the functions pass through zero there.
//!
//! The error grows slowly with the depth of the barrier, through the inward integration.

// The short names (F, G, f, g, p, q, c, d) follow DLMF and Barnett's papers.
#![allow(clippy::many_single_char_names, clippy::similar_names)]

use crate::complex::Complex;
use crate::error::NumericsError;
use crate::ode;

/// The largest `l_max` that [`coulomb_waves`] accepts.
pub const MAX_L: u32 = 10_000;

/// The largest ρ that [`coulomb_waves`] accepts. CF1 needs about ρ terms.
pub const MAX_RHO: f64 = 1.0e5;

/// The largest |η| that [`coulomb_waves`] accepts. Beyond this, G₀ near the turning point
/// is outside the range of f64 for most ρ.
pub const MAX_ETA: f64 = 1.0e3;

/// Iteration limit for the continued fractions and step limit for the inward integration.
const MAX_ITERATIONS: usize = 1_000_000;

/// Convergence test for the continued fractions.
const CF_EPS: f64 = 1.0e-16;

/// A value that replaces an exact zero in Lentz's method.
const TINY: f64 = 1.0e-300;

/// Relative tolerance of the inward integration.
const ODE_RTOL: f64 = 1.0e-13;

/// ln of the largest f64.
const LN_MAX: f64 = 709.78;

/// Below this ρ (and inside the turning point) G₀ comes from inward integration.
const RHO_MIN_CF2: f64 = 1.0;

/// F_L, G_L and their ρ derivatives for L = 0 ..= `l_max`, at one (η, ρ).
#[derive(Debug, Clone, PartialEq)]
pub struct CoulombWaves {
    f: Vec<f64>,
    g: Vec<f64>,
    fp: Vec<f64>,
    gp: Vec<f64>,
}

impl CoulombWaves {
    /// The regular functions F_L, indexed by L.
    #[must_use]
    pub fn f(&self) -> &[f64] {
        &self.f
    }

    /// The irregular functions G_L, indexed by L.
    #[must_use]
    pub fn g(&self) -> &[f64] {
        &self.g
    }

    /// dF_L/dρ, indexed by L.
    #[must_use]
    pub fn f_prime(&self) -> &[f64] {
        &self.fp
    }

    /// dG_L/dρ, indexed by L.
    #[must_use]
    pub fn g_prime(&self) -> &[f64] {
        &self.gp
    }

    /// The largest L held.
    #[must_use]
    pub fn l_max(&self) -> u32 {
        // The length is l_max + 1 ≤ MAX_L + 1, so it fits in u32.
        u32::try_from(self.f.len() - 1).unwrap_or(u32::MAX)
    }
}

/// R_L = √(1 + η²/L²) (DLMF 33.4.1).
fn r_coef(eta: f64, l: f64) -> f64 {
    (1.0 + (eta / l).powi(2)).sqrt()
}

/// S_L = L/ρ + η/L (DLMF 33.4.1).
fn s_coef(eta: f64, rho: f64, l: f64) -> f64 {
    l / rho + eta / l
}

/// Lentz's method: an exact zero is replaced by a tiny number.
fn nonzero(v: f64) -> f64 {
    if v == 0.0 { TINY } else { v }
}

/// [`nonzero`] for a complex value.
fn nonzero_c(v: Complex) -> Complex {
    if v.re == 0.0 && v.im == 0.0 {
        Complex::new(TINY, 0.0)
    } else {
        v
    }
}

/// CF1 (DLMF 33.8.1): F′_L/F_L, by the modified Lentz method.
fn cf1(eta: f64, rho: f64, l: u32, max_iter: usize) -> Result<f64, NumericsError> {
    let l = f64::from(l);
    let mut f = nonzero(s_coef(eta, rho, l + 1.0));
    let mut c = f;
    let mut d = 0.0;
    let mut k = l + 1.0;
    for _ in 0..max_iter {
        let a = -(r_coef(eta, k)).powi(2);
        let b = s_coef(eta, rho, k) + s_coef(eta, rho, k + 1.0);
        d = 1.0 / nonzero(b + a * d);
        c = nonzero(b + a / c);
        let delta = c * d;
        f *= delta;
        if (delta - 1.0).abs() < CF_EPS {
            return Ok(f);
        }
        k += 1.0;
    }
    Err(NumericsError::NoConvergence {
        method: "Coulomb CF1",
        iterations: max_iter,
    })
}

/// CF2 at L = 0 (DLMF 33.8.2–3): H⁺′₀/H⁺₀ = p + iq, by the modified Lentz method.
fn cf2(eta: f64, rho: f64, max_iter: usize) -> Result<Complex, NumericsError> {
    let one = Complex::new(1.0, 0.0);
    // a = 1 + iη and b = iη; the k-th partial numerator is (a + k − 1)(b + k − 1).
    let mut f = Complex::new(TINY, 0.0);
    let mut c = f;
    let mut d = Complex::new(0.0, 0.0);
    for k in 1..=max_iter {
        #[allow(clippy::cast_precision_loss)] // k < 2^53
        let kf = k as f64;
        let num = Complex::new(kf, eta) * Complex::new(kf - 1.0, eta);
        let den = Complex::new(2.0 * (rho - eta), 2.0 * kf);
        d = one / nonzero_c(den + num * d);
        c = nonzero_c(den + num / c);
        let delta = c * d;
        f = f * delta;
        if (delta - one).abs() < CF_EPS {
            // p + iq = i(1 − η/ρ) + (i/ρ) K.
            return Ok(Complex::new(0.0, 1.0 - eta / rho) + Complex::new(0.0, 1.0 / rho) * f);
        }
    }
    Err(NumericsError::NoConvergence {
        method: "Coulomb CF2",
        iterations: max_iter,
    })
}

/// G₀ and G₀′ from Steed's formulas (DLMF 33.8.5), given f₀ = F₀′/F₀ and CF2.
fn steed_g(f0: f64, pq: Complex) -> (f64, f64, f64) {
    let (p, q) = (pq.re, pq.im);
    let w = f0 - p;
    let f = (q / (w * w + q * q)).sqrt();
    let g = w * f / q;
    let gp = (p * w - q * q) * f / q;
    (f, g, gp)
}

/// Coulomb functions F_L, G_L, F′_L and G′_L for L = 0 ..= `l_max`.
///
/// # Errors
///
/// - [`NumericsError::InvalidArgument`] if ρ is not in (0, [`MAX_RHO`]], η is not finite or
///   |η| > [`MAX_ETA`], or `l_max` > [`MAX_L`].
/// - [`NumericsError::Overflow`] if G_L (which grows without limit inside the barrier) is
///   too large for f64. F_L that are too small for f64 are returned as zero.
/// - [`NumericsError::NoConvergence`] if a continued fraction or the inward integration
///   does not converge (not seen in the accepted domain).
///
/// # Examples
///
/// For η = 0 the functions are Riccati–Bessel functions: F₀ = sin ρ and G₀ = cos ρ
/// (DLMF 33.5.5).
///
/// ```
/// use nuc_numerics::coulomb_waves;
///
/// let w = coulomb_waves(0.0, 1.0, 0)?;
/// assert!((w.f()[0] - 1.0_f64.sin()).abs() < 1e-14);
/// assert!((w.g()[0] - 1.0_f64.cos()).abs() < 1e-14);
/// # Ok::<(), nuc_numerics::NumericsError>(())
/// ```
pub fn coulomb_waves(eta: f64, rho: f64, l_max: u32) -> Result<CoulombWaves, NumericsError> {
    coulomb_waves_limited(eta, rho, l_max, MAX_ITERATIONS)
}

fn coulomb_waves_limited(
    eta: f64,
    rho: f64,
    l_max: u32,
    max_iter: usize,
) -> Result<CoulombWaves, NumericsError> {
    if !(rho > 0.0 && rho <= MAX_RHO) {
        return Err(NumericsError::InvalidArgument {
            name: "rho",
            value: rho,
            reason: "must be > 0 and <= MAX_RHO",
        });
    }
    if !(eta.is_finite() && eta.abs() <= MAX_ETA) {
        return Err(NumericsError::InvalidArgument {
            name: "eta",
            value: eta,
            reason: "must be finite with |eta| <= MAX_ETA",
        });
    }
    if l_max > MAX_L {
        return Err(NumericsError::InvalidArgument {
            name: "l_max",
            value: f64::from(l_max),
            reason: "must be <= MAX_L",
        });
    }

    let n = l_max as usize + 1;

    // Step 1: F′_L/F_L, the ratios F_L/F_{L+1} and the sign of F₀.
    let down = downward(eta, rho, l_max, max_iter)?;
    let f0_deriv = down.deriv[0];

    // Step 2 or 3: F₀, G₀ and G₀′.
    let rho_m = (2.0 * eta).max(RHO_MIN_CF2);
    let (f0, g0, gp0) = if rho >= rho_m {
        let (f, g, gp) = steed_g(f0_deriv, cf2(eta, rho, max_iter)?);
        (down.f0_sign * f, down.f0_sign * g, down.f0_sign * gp)
    } else {
        if wkb_ln_g0(eta, rho) > LN_MAX {
            return Err(NumericsError::Overflow {
                what: "Coulomb G_L",
            });
        }
        // G at ρ_m by Steed's method, with its sign fixed by the sign of F₀(ρ_m).
        let at_m = downward(eta, rho_m, 0, max_iter)?;
        let (_, g_m, gp_m) = steed_g(at_m.deriv[0], cf2(eta, rho_m, max_iter)?);
        let (g_m, gp_m) = (at_m.f0_sign * g_m, at_m.f0_sign * gp_m);
        let atol = ODE_RTOL * g_m.abs().max(gp_m.abs());
        let [g, gp] = ode::integrate_limited(
            &|x, y: &[f64; 2]| [y[1], (2.0 * eta / x - 1.0) * y[0]],
            rho_m,
            [g_m, gp_m],
            rho,
            ODE_RTOL,
            atol,
            max_iter,
        )?;
        let f = 1.0 / (f0_deriv * g - gp);
        (f, g, gp)
    };

    // Step 4: G upward, F from the ratios.
    let mut f = vec![0.0; n];
    let mut g = vec![0.0; n];
    let mut fp = vec![0.0; n];
    let mut gp = vec![0.0; n];
    f[0] = f0;
    g[0] = g0;
    fp[0] = f0 * f0_deriv;
    gp[0] = gp0;
    for l in 1..n {
        #[allow(clippy::cast_precision_loss)] // l ≤ MAX_L
        let lf = l as f64;
        let r = r_coef(eta, lf);
        let s = s_coef(eta, rho, lf);
        g[l] = (s * g[l - 1] - gp[l - 1]) / r;
        gp[l] = r * g[l - 1] - s * g[l];
        f[l] = f[l - 1] / down.ratio[l - 1];
        fp[l] = f[l] * down.deriv[l];
    }
    if g.iter().chain(&gp).any(|v| !v.is_finite()) {
        return Err(NumericsError::Overflow {
            what: "Coulomb G_L",
        });
    }
    Ok(CoulombWaves { f, g, fp, gp })
}

/// The WKB estimate of ln G₀(η, ρ) inside the turning point ρ_tp = 2η (η > 0):
/// ∫_ρ^{2η} √(2η/x − 1) dx = 2η (arccos √t − √(t(1 − t))), t = ρ/(2η).
///
/// The WKB amplitude factor (2η/x − 1)^{−1/4} is below 1 deep in the barrier, so this is an
/// upper bound there. It tends to πη as ρ → 0, in agreement with G₀ ~ e^{πη}/√(2πη)
/// (DLMF 33.2.5 and 33.5.2). Returns 0 outside the barrier.
fn wkb_ln_g0(eta: f64, rho: f64) -> f64 {
    if rho >= 2.0 * eta {
        return 0.0;
    }
    let t = rho / (2.0 * eta);
    2.0 * eta * (t.sqrt().acos() - (t * (1.0 - t)).sqrt())
}

/// The results of CF1 and downward recurrence of F at one (η, ρ).
struct Downward {
    /// The sign of F₀.
    f0_sign: f64,
    /// F_L/F_{L+1} for L = 0 .. l_max.
    ratio: Vec<f64>,
    /// F′_L/F_L for L = 0 ..= l_max.
    deriv: Vec<f64>,
}

/// CF1 at a top L inside the turning point, where F > 0, then downward recurrence of F
/// (DLMF 33.4.3–4) with rescaling.
fn downward(eta: f64, rho: f64, l_max: u32, max_iter: usize) -> Result<Downward, NumericsError> {
    let n = l_max as usize + 1;
    // ρ < ρ_tp(L) is the same as L(L+1) > ρ² − 2ηρ (DLMF 33.2.2).
    let mut l_top = l_max.max(1);
    while f64::from(l_top) * f64::from(l_top + 1) <= rho * (rho - 2.0 * eta) {
        l_top += 1;
    }
    let mut big_f = 1.0;
    let mut big_fp = cf1(eta, rho, l_top, max_iter)?;
    let mut ratio = vec![0.0; n - 1];
    let mut deriv = vec![0.0; n];
    if l_top == l_max {
        deriv[n - 1] = big_fp;
    }
    for l in (1..=l_top).rev() {
        let lf = f64::from(l);
        let r = r_coef(eta, lf);
        let s = s_coef(eta, rho, lf);
        let f_down = (s * big_f + big_fp) / r;
        let fp_down = s * f_down - r * big_f;
        let idx = (l - 1) as usize;
        if idx + 1 < n {
            ratio[idx] = f_down / big_f;
        }
        if idx < n {
            deriv[idx] = fp_down / f_down;
        }
        // Rescale; a positive factor keeps the sign.
        let scale = f_down.abs().max(fp_down.abs());
        big_f = f_down / scale;
        big_fp = fp_down / scale;
    }
    Ok(Downward {
        f0_sign: big_f.signum(),
        ratio,
        deriv,
    })
}

/// The Coulomb phase shift σ_L(η) = arg Γ(L + 1 + iη) (DLMF 33.2.10).
///
/// The branch is the continuous one with σ_L(0) = 0, so σ_L(−η) = −σ_L(η). The value
/// comes from Stirling's series for ln Γ (DLMF 5.11.1) after shifting the argument to
/// real part ≥ 11 with the recurrence Γ(z + 1) = zΓ(z) (DLMF 5.5.1).
///
/// **Accuracy:** compared with `mpmath`, the measured error is below 1e-15·max(|σ_L|, 1)
/// for |η| ≤ 1000 and L ≤ 50.
///
/// # Examples
///
/// ```
/// use nuc_numerics::coulomb_phase;
///
/// assert_eq!(coulomb_phase(3, 0.0), 0.0);
/// ```
#[must_use]
pub fn coulomb_phase(l: u32, eta: f64) -> f64 {
    // Bernoulli terms B_{2k}/(2k(2k − 1)) for k = 1..8 (DLMF 24.2, Table 24.2.1).
    const STIRLING: [f64; 8] = [
        1.0 / 12.0,
        -1.0 / 360.0,
        1.0 / 1260.0,
        -1.0 / 1680.0,
        1.0 / 1188.0,
        -691.0 / 360_360.0,
        1.0 / 156.0,
        -3617.0 / 122_400.0,
    ];
    const SHIFT_TO: u32 = 10;
    let first = l + 1;
    let shift = SHIFT_TO.saturating_sub(first - 1);
    // arg Γ(z) = arg Γ(z + N) − Σ arg(z + k), z = L + 1 + iη; each arg(z + k) is in (−π/2, π/2).
    let mut sum = 0.0;
    for k in 0..shift {
        sum += eta.atan2(f64::from(first + k));
    }
    let w = Complex::new(f64::from(first + shift), eta);
    // Im[(w − ½) ln w − w] + Im Σ c_k w^{1−2k}; ½ ln 2π is real.
    let ln_w = w.ln();
    let mut im = ((w - Complex::new(0.5, 0.0)) * ln_w).im - eta;
    let inv = Complex::new(1.0, 0.0) / w;
    let inv2 = inv * inv;
    let mut power = inv;
    for c in STIRLING {
        im += c * power.im;
        power = power * inv2;
    }
    im - sum
}

#[cfg(test)]
mod tests;
