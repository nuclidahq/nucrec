//! Tests of the Coulomb functions. Each physics test compares with an independent source:
//! closed forms and limits from NIST DLMF chapter 33, or values from `mpmath` 1.3
//! (`coulombf`, `coulombg` and `loggamma` at 40 significant digits; the derivatives by
//! `mpmath.diff`).

// Reference values are kept exactly as `mpmath` printed them.
#![allow(clippy::unreadable_literal, clippy::excessive_precision)]

use super::*;

/// Tolerance against `mpmath`. The measured largest error is 3.2e-12 (module docs).
const TOL: f64 = 1.0e-11;

/// Is ρ inside the turning point of partial wave L (DLMF 33.2.2)?
fn inside_barrier(eta: f64, rho: f64, l: usize) -> bool {
    #[allow(clippy::cast_precision_loss)]
    let l = l as f64;
    l * (l + 1.0) > rho * (rho - 2.0 * eta)
}

/// Inside the barrier the error is relative to the value. Outside it, the functions
/// oscillate through zero, and the error is relative to the amplitude `amp`.
fn assert_close(what: &str, got: f64, want: f64, scale: f64) {
    assert!(
        (got - want).abs() <= TOL * scale,
        "{what}: got {got:e}, want {want:e}, error/scale {:e}",
        (got - want).abs() / scale
    );
}

/// (η, ρ, L, F_L, G_L, F′_L, G′_L) from `mpmath`.
const MPMATH: [(f64, f64, usize, f64, f64, f64, f64); 27] = [
    (
        -50.0,
        1.0,
        0,
        1.2782813402110662e-1,
        2.8854189980762164e-1,
        2.9286910293639622,
        -1.2121738897651312,
    ),
    (
        -50.0,
        20.0,
        10,
        3.1202871505487882e-3,
        6.46486415900389e-1,
        1.5468171923533796,
        -1.184910933724752e-3,
    ),
    (
        -5.0,
        0.01,
        0,
        5.3292834111660738e-2,
        2.1348337060709278e-1,
        5.058081862977413,
        1.497694131781164,
    ),
    (
        -5.0,
        3.0,
        2,
        -4.1144123335863007e-1,
        5.9470871471323597e-1,
        1.1184899804921367,
        8.1378392376643886e-1,
    ),
    (
        -1.0,
        0.1,
        0,
        2.2623923455977693e-1,
        4.8298161457148647e-1,
        2.0202624935131183,
        -1.0718900756539422e-1,
    ),
    (
        -0.1,
        0.5,
        1,
        9.2426268199634272e-2,
        2.0188192679322736,
        3.5567173548528565e-1,
        -3.0506808598435881,
    ),
    (
        0.1,
        5.0,
        0,
        -1.0100564566806128,
        3.9854764168586042e-5,
        2.0261918688491058e-3,
        9.9004358878407543e-1,
    ),
    (
        0.5,
        2.0,
        3,
        6.891295803598339e-2,
        4.6460853642117137,
        1.3103168516256103e-1,
        -5.6769527309211139,
    ),
    (
        1.0,
        0.001,
        0,
        1.0853095367956857e-4,
        9.1129921669381456,
        1.086394123154319e-1,
        -9.1862148177017839e+1,
    ),
    (
        1.0,
        1.0,
        0,
        2.2752621051056003e-1,
        2.0430971621035381,
        3.48734422858357e-1,
        -1.2635981133124527,
    ),
    (
        1.0,
        1.0,
        5,
        2.0761774888088648e-5,
        4.3092198701805237e+3,
        1.2641957243178511e-4,
        -2.192636559017882e+4,
    ),
    (
        1.0,
        10.0,
        2,
        -9.636148187635739e-1,
        4.8130490939418969e-1,
        4.2484783215257622e-1,
        8.2555668214009642e-1,
    ),
    (
        2.0,
        7.0,
        4,
        8.48022033189934e-1,
        1.3766514448743943,
        3.8231117318350367e-1,
        -5.585830939597898e-1,
    ),
    (
        5.0,
        2.0,
        0,
        2.862202967963226e-4,
        8.6969011404568501e+2,
        6.2008368089474031e-4,
        -1.6096669523497767e+3,
    ),
    (
        5.0,
        10.0,
        1,
        8.5320069340696609e-1,
        1.7087195200549297,
        3.2929551773295255e-1,
        -5.1257145518341781e-1,
    ),
    (
        13.0,
        2.6,
        0,
        5.4154252006644065e-12,
        3.0733190371285352e+10,
        1.6849137136614801e-11,
        -8.9036824057576659e+10,
    ),
    (
        13.0,
        26.0,
        3,
        9.5727546476385186e-1,
        2.0830618848720385,
        2.7084751056755739e-1,
        -4.5525858560655057e-1,
    ),
    (
        13.0,
        100.0,
        20,
        -9.5062303627611875e-1,
        5.4150291543909367e-1,
        4.535882646371599e-1,
        7.935644345892968e-1,
    ),
    (
        20.0,
        0.001,
        2,
        7.8093224914850359e-35,
        2.552553445941389e+30,
        2.3479979010117164e-31,
        -5.1305473311904299e+33,
    ),
    (
        20.0,
        30.0,
        0,
        1.7221162055820352e-2,
        5.0586362861932887e+1,
        1.0477314487900784e-2,
        -2.7291466509231207e+1,
    ),
    (
        50.0,
        1.0,
        0,
        4.4082260294770358e-61,
        1.1388826146938088e+59,
        4.5017947915895476e-60,
        -1.105429745288634e+60,
    ),
    (
        50.0,
        1.0,
        10,
        1.4546300062076889e-65,
        2.3759476470302682e+63,
        2.160129613508684e-64,
        -3.346311506521094e+64,
    ),
    (
        50.0,
        100.0,
        0,
        1.355353077945892,
        2.3488048991127221,
        2.1564227071345227e-1,
        -3.6411056729245332e-1,
    ),
    (
        50.0,
        200.0,
        15,
        1.0034654725140381,
        -6.4482717731491928e-1,
        -4.5452721294787895e-1,
        -7.0446718858292615e-1,
    ),
    (
        100.0,
        150.0,
        0,
        8.8757375506834943e-9,
        9.7591834097114804e+7,
        5.1826108150069357e-9,
        -5.5682077385655889e+7,
    ),
    (
        0.0,
        30.0,
        20,
        -4.4134780060287267e-1,
        1.0823410081984168,
        7.9849218021579733e-1,
        3.0760132585058207e-1,
    ),
    (
        0.2,
        0.05,
        20,
        2.654597192613612e-53,
        4.5938675716918449e+49,
        1.1149530158176724e-50,
        -1.8375870773344827e+52,
    ),
];

#[test]
fn agrees_with_mpmath() {
    for &(eta, rho, l, f, g, fp, gp) in &MPMATH {
        let w = coulomb_waves(eta, rho, 20).unwrap();
        let what = format!("eta={eta} rho={rho} L={l}");
        let inside = inside_barrier(eta, rho, l);
        let scale = |want: f64, amp: f64| if inside { want.abs() } else { amp };
        let (amp, amp_p) = (f.hypot(g), fp.hypot(gp));
        assert_close(&format!("{what} F"), w.f()[l], f, scale(f, amp));
        assert_close(&format!("{what} G"), w.g()[l], g, scale(g, amp));
        assert_close(&format!("{what} F'"), w.f_prime()[l], fp, scale(fp, amp_p));
        assert_close(&format!("{what} G'"), w.g_prime()[l], gp, scale(gp, amp_p));
    }
}

/// The values do not depend on `l_max`.
#[test]
fn l_max_does_not_change_values() {
    for &(eta, rho, l, f, g, _, _) in &MPMATH {
        let l32 = u32::try_from(l).unwrap();
        let w = coulomb_waves(eta, rho, l32).unwrap();
        assert_eq!(w.l_max(), l32);
        assert_eq!(w.f().len(), l + 1);
        let inside = inside_barrier(eta, rho, l);
        let amp = f.hypot(g);
        let scale = |want: f64| if inside { want.abs() } else { amp };
        assert_close("F", w.f()[l], f, scale(f));
        assert_close("G", w.g()[l], g, scale(g));
    }
}

/// η = 0: Riccati–Bessel functions. F₀ = sin ρ, G₀ = cos ρ (DLMF 33.5.5),
/// F₁ = sin ρ/ρ − cos ρ and G₁ = cos ρ/ρ + sin ρ (DLMF 10.49.3 and 10.49.4 with
/// F_L = ρ j_L(ρ), G_L = −ρ y_L(ρ), DLMF 33.5.4).
#[test]
fn zero_eta_closed_forms() {
    for rho in [1.0e-3, 0.3, 1.0, 2.5, 7.0, 20.0, 150.0] {
        let w = coulomb_waves(0.0, rho, 1).unwrap();
        let (s, c) = rho.sin_cos();
        let cases = [
            ("F0", w.f()[0], s, 1.0),
            ("G0", w.g()[0], c, 1.0),
            ("F0'", w.f_prime()[0], c, 1.0),
            ("G0'", w.g_prime()[0], -s, 1.0),
            ("F1", w.f()[1], s / rho - c, 1.0 + 1.0 / rho),
            ("G1", w.g()[1], c / rho + s, 1.0 + 1.0 / rho),
        ];
        for (what, got, want, amp) in cases {
            assert!(
                (got - want).abs() <= 1.0e-13 * amp.max(want.abs()),
                "rho={rho} {what}: {got} vs {want}"
            );
        }
    }
}

/// The Wronskian F′_L G_L − F_L G′_L = 1 (DLMF 33.2.12) and the cross relation
/// F_{L−1} G_L − F_L G_{L−1} = L/√(L² + η²) (DLMF 33.2.13), on a grid that includes the
/// classically forbidden region, the turning point and the oscillating region.
#[test]
fn wronskians() {
    for eta in [-30.0, -2.0, -0.3, 0.0, 0.4, 1.0, 3.0, 10.0, 40.0] {
        for rho in [1.0e-4, 0.02, 0.7, 1.0, 3.3, 9.0, 25.0, 80.0, 300.0, 2000.0] {
            let w = match coulomb_waves(eta, rho, 30) {
                Ok(w) => w,
                // G_30 is too large for f64 deep in the barrier.
                Err(NumericsError::Overflow { .. }) => coulomb_waves(eta, rho, 5).unwrap(),
                Err(e) => panic!("eta={eta} rho={rho}: {e}"),
            };
            let (f, g, fp, gp) = (w.f(), w.g(), w.f_prime(), w.g_prime());
            for l in 0..f.len() {
                let wr = fp[l] * g[l] - f[l] * gp[l];
                assert!(
                    (wr - 1.0).abs() < 1.0e-12,
                    "eta={eta} rho={rho} L={l}: {wr}"
                );
                if l > 0 {
                    #[allow(clippy::cast_precision_loss)]
                    let lf = l as f64;
                    let want = lf / lf.hypot(eta);
                    let got = f[l - 1] * g[l] - f[l] * g[l - 1];
                    assert!(
                        (got - want).abs() < 1.0e-12,
                        "eta={eta} rho={rho} L={l}: {got} vs {want}"
                    );
                }
            }
        }
    }
}

/// C_L(η) from DLMF 33.2.5–6: C₀ = √(2πη/(e^{2πη} − 1)) and, with
/// |Γ(L + 1 + iη)| = |L + iη| |Γ(L + iη)| (DLMF 5.5.1), C_L = C_{L−1}·2√(L² + η²)/(2L(2L + 1)).
fn c_l(l: u32, eta: f64) -> f64 {
    let two_pi_eta = 2.0 * std::f64::consts::PI * eta;
    let mut c = if eta == 0.0 {
        1.0
    } else {
        (two_pi_eta / two_pi_eta.exp_m1()).sqrt()
    };
    for k in 1..=l {
        let k = f64::from(k);
        c *= 2.0 * k.hypot(eta) / (2.0 * k * (2.0 * k + 1.0));
    }
    c
}

/// Small-ρ limits: F_L ~ C_L ρ^{L+1} (DLMF 33.5.1) and G_L ~ ρ^{−L}/((2L + 1) C_L)
/// (DLMF 33.5.2). The first correction is of relative order ηρ/(L + 1).
#[test]
fn small_rho_limits() {
    let rho = 1.0e-7;
    for eta in [-2.0, 0.0, 0.5, 3.0] {
        let w = coulomb_waves(eta, rho, 5).unwrap();
        for l in 0..=5_u32 {
            let c = c_l(l, eta);
            let li = l as usize;
            let f_lim = c * rho.powi(i32::try_from(l + 1).unwrap());
            assert!(
                (w.f()[li] / f_lim - 1.0).abs() < 1.0e-5,
                "eta={eta} L={l}: F={} limit={f_lim}",
                w.f()[li]
            );
            // G₀ has a ρ ln ρ correction, so only L ≥ 1 is checked.
            if l > 0 {
                let g_lim = rho.powi(-i32::try_from(l).unwrap()) / (f64::from(2 * l + 1) * c);
                assert!(
                    (w.g()[li] / g_lim - 1.0).abs() < 1.0e-5,
                    "eta={eta} L={l}: G={} limit={g_lim}",
                    w.g()[li]
                );
            }
        }
    }
}

/// σ_L(η) from `mpmath`: Im loggamma(L + 1 + iη).
#[test]
fn phase_agrees_with_mpmath() {
    let cases: [(u32, f64, f64); 12] = [
        (0, 0.1, -5.732294041671972e-2),
        (0, 1.0, -3.016403204675332e-1),
        (0, -1.0, 3.016403204675332e-1),
        (0, 13.0, 2.1123328287489694e+1),
        (0, 200.0, 8.6044845480599089e+2),
        (1, 0.5, 2.1958931009537835e-1),
        (3, 2.0, 2.6101958010488947),
        (10, -7.0, -1.6922521183213245e+1),
        (20, 50.0, 1.7371115757884426e+2),
        (0, 0.001, -5.7721526421610587e-4),
        (50, 0.25, 9.8049843939110683e-1),
        (5, 1000.0, 5.916379575521172e+3),
    ];
    for (l, eta, want) in cases {
        let got = coulomb_phase(l, eta);
        assert!(
            (got - want).abs() <= 1.0e-14 * want.abs().max(1.0),
            "L={l} eta={eta}: {got} vs {want}"
        );
    }
}

/// σ₀ ~ −γη as η → 0 (DLMF 33.5.7), σ_L(0) = 0, σ_L(−η) = −σ_L(η), and
/// σ_L − σ_{L−1} = arctan(η/L) (from DLMF 33.2.10 and 5.5.1).
#[test]
fn phase_properties() {
    const EULER_GAMMA: f64 = 0.577_215_664_901_532_9;
    let eta = 1.0e-6;
    assert!((coulomb_phase(0, eta) + EULER_GAMMA * eta).abs() < 1.0e-17);
    for l in [0, 1, 7, 40] {
        assert!(coulomb_phase(l, 0.0).abs() < f64::EPSILON);
        for eta in [0.3, 4.0, 90.0] {
            assert!((coulomb_phase(l, -eta) + coulomb_phase(l, eta)).abs() < 1.0e-12);
            if l > 0 {
                let step = coulomb_phase(l, eta) - coulomb_phase(l - 1, eta);
                let want = (eta / f64::from(l)).atan();
                assert!((step - want).abs() < 1.0e-12, "L={l} eta={eta}");
            }
        }
    }
}

#[test]
fn bad_arguments() {
    let name_of = |r: Result<CoulombWaves, NumericsError>| {
        if let Err(NumericsError::InvalidArgument { name, .. }) = r {
            name
        } else {
            "not an InvalidArgument error"
        }
    };
    for rho in [0.0, -1.0, f64::NAN, f64::INFINITY, 2.0 * MAX_RHO] {
        assert_eq!(name_of(coulomb_waves(1.0, rho, 0)), "rho");
    }
    for eta in [f64::NAN, f64::NEG_INFINITY, 2.0 * MAX_ETA, -2.0 * MAX_ETA] {
        assert_eq!(name_of(coulomb_waves(eta, 1.0, 0)), "eta");
    }
    assert_eq!(name_of(coulomb_waves(1.0, 1.0, MAX_L + 1)), "l_max");
}

#[test]
fn large_values_are_overflow_errors() {
    let overflow = Err(NumericsError::Overflow {
        what: "Coulomb G_L",
    });
    // G_100(0, 10⁻³) ~ 199!!·10³⁰⁰ (DLMF 33.5.2).
    assert_eq!(coulomb_waves(0.0, 1.0e-3, 100), overflow);
    // G₀(1000, 1) ~ e^{1000π}.
    assert_eq!(coulomb_waves(1000.0, 1.0, 0), overflow);
}

#[test]
fn continued_fraction_limits() {
    assert_eq!(
        coulomb_waves_limited(1.0, 10.0, 0, 2),
        Err(NumericsError::NoConvergence {
            method: "Coulomb CF1",
            iterations: 2
        })
    );
    // CF1 and CF2 need fewer than 200 terms here, but the inward integration from ρ_m = 100
    // to ρ = 1 needs more than 200 steps.
    assert_eq!(
        coulomb_waves_limited(50.0, 1.0, 0, 200),
        Err(NumericsError::NoConvergence {
            method: "Dormand-Prince integration",
            iterations: 200
        })
    );
    assert_eq!(
        cf2(1.0, 10.0, 2),
        Err(NumericsError::NoConvergence {
            method: "Coulomb CF2",
            iterations: 2
        })
    );
}

/// Lentz's method replaces an exact zero by a tiny number.
#[test]
fn lentz_zero_guard() {
    assert!((nonzero(0.0) - TINY).abs() < f64::MIN_POSITIVE);
    assert!((nonzero(2.0) - 2.0).abs() < f64::EPSILON);
    assert_eq!(nonzero_c(Complex::new(0.0, 0.0)), Complex::new(TINY, 0.0));
    assert_eq!(nonzero_c(Complex::new(0.0, 1.0)), Complex::new(0.0, 1.0));
}

/// The WKB estimate tends to πη at ρ → 0 and is zero outside the barrier.
#[test]
fn wkb_estimate() {
    let eta = 7.0;
    assert!((wkb_ln_g0(eta, 1.0e-12) - std::f64::consts::PI * eta).abs() < 1.0e-4);
    assert!(wkb_ln_g0(eta, 14.0).abs() < f64::EPSILON);
    assert!(wkb_ln_g0(-eta, 1.0).abs() < f64::EPSILON);
}
