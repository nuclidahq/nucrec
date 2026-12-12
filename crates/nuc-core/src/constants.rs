//! Fundamental physical constants, CODATA 2022.
//!
//! Source: E. Tiesinga et al. / NIST, *CODATA Recommended Values of the Fundamental Physical
//! Constants: 2022*, <https://physics.nist.gov/cuu/Constants/>.
//!
//! Each constant `X` with an uncertainty has a companion `X_UNC` that holds its standard
//! uncertainty in the same unit. Constants without `_UNC` are exact in the SI, except the
//! masses in u (`*_MASS_U`): their relative uncertainties are below 10⁻¹⁰ (CODATA 2022),
//! far below that of m_u c², so only the MeV values carry one.
//!
//! Masses are rest-mass energies of the **bare** particles (nuclei, not neutral atoms).

/// Speed of light in vacuum, m/s (exact).
pub const SPEED_OF_LIGHT: f64 = 299_792_458.0;

/// Planck constant h, J s (exact).
pub const PLANCK: f64 = 6.626_070_15e-34;

/// Elementary charge e, C (exact).
pub const ELEMENTARY_CHARGE: f64 = 1.602_176_634e-19;

/// Boltzmann constant in MeV/K (exact; 8.617 333 262... × 10⁻¹¹ MeV/K).
pub const BOLTZMANN_MEV_PER_K: f64 = 1.380_649e-23 / 1.602_176_634e-13;

/// Reduced Planck constant times c, ħc, in MeV fm (exact; 197.326 980 4... MeV fm).
pub const HBAR_C_MEV_FM: f64 =
    PLANCK * SPEED_OF_LIGHT / (2.0 * std::f64::consts::PI) / (ELEMENTARY_CHARGE * 1.0e6) * 1.0e15;

/// Fine-structure constant α (dimensionless).
pub const FINE_STRUCTURE: f64 = 7.297_352_564_3e-3;
/// Standard uncertainty of [`FINE_STRUCTURE`].
pub const FINE_STRUCTURE_UNC: f64 = 0.000_000_001_1e-3;

/// Coulomb constant e²/(4πε₀) = αħc, in MeV fm.
pub const COULOMB_MEV_FM: f64 = FINE_STRUCTURE * HBAR_C_MEV_FM;
/// Standard uncertainty of [`COULOMB_MEV_FM`]. ħc is exact, so all of it comes from α.
pub const COULOMB_MEV_FM_UNC: f64 = COULOMB_MEV_FM * (FINE_STRUCTURE_UNC / FINE_STRUCTURE);

/// Atomic mass constant energy equivalent m_u c², MeV.
pub const ATOMIC_MASS_UNIT_MEV: f64 = 931.494_103_72;
/// Standard uncertainty of [`ATOMIC_MASS_UNIT_MEV`].
pub const ATOMIC_MASS_UNIT_MEV_UNC: f64 = 0.000_000_29;

/// Electron mass energy equivalent, MeV.
pub const ELECTRON_MASS_MEV: f64 = 0.510_998_950_69;
/// Standard uncertainty of [`ELECTRON_MASS_MEV`].
pub const ELECTRON_MASS_MEV_UNC: f64 = 0.000_000_000_16;

/// Neutron mass energy equivalent, MeV.
pub const NEUTRON_MASS_MEV: f64 = 939.565_421_94;
/// Standard uncertainty of [`NEUTRON_MASS_MEV`].
pub const NEUTRON_MASS_MEV_UNC: f64 = 0.000_000_48;

/// Proton mass energy equivalent, MeV.
pub const PROTON_MASS_MEV: f64 = 938.272_089_43;
/// Standard uncertainty of [`PROTON_MASS_MEV`].
pub const PROTON_MASS_MEV_UNC: f64 = 0.000_000_29;

/// Deuteron mass energy equivalent, MeV.
pub const DEUTERON_MASS_MEV: f64 = 1_875.612_945_00;
/// Standard uncertainty of [`DEUTERON_MASS_MEV`].
pub const DEUTERON_MASS_MEV_UNC: f64 = 0.000_000_58;

/// Triton mass energy equivalent, MeV.
pub const TRITON_MASS_MEV: f64 = 2_808.921_136_68;
/// Standard uncertainty of [`TRITON_MASS_MEV`].
pub const TRITON_MASS_MEV_UNC: f64 = 0.000_000_88;

/// Helion (³He nucleus) mass energy equivalent, MeV.
pub const HELION_MASS_MEV: f64 = 2_808.391_611_12;
/// Standard uncertainty of [`HELION_MASS_MEV`].
pub const HELION_MASS_MEV_UNC: f64 = 0.000_000_88;

/// Alpha particle mass energy equivalent, MeV.
pub const ALPHA_MASS_MEV: f64 = 3_727.379_411_8;
/// Standard uncertainty of [`ALPHA_MASS_MEV`].
pub const ALPHA_MASS_MEV_UNC: f64 = 0.000_001_2;

/// Neutron mass in atomic mass units u.
pub const NEUTRON_MASS_U: f64 = 1.008_664_916_06;
/// Proton mass in atomic mass units u.
pub const PROTON_MASS_U: f64 = 1.007_276_466_578_9;
/// Deuteron mass in atomic mass units u.
pub const DEUTERON_MASS_U: f64 = 2.013_553_212_544;
/// Triton mass in atomic mass units u.
pub const TRITON_MASS_U: f64 = 3.015_500_715_97;
/// Helion mass in atomic mass units u.
pub const HELION_MASS_U: f64 = 3.014_932_246_932;
/// Alpha particle mass in atomic mass units u.
pub const ALPHA_MASS_U: f64 = 4.001_506_179_129;

/// A named constant with its standard uncertainty and unit, for display (CLI, Python).
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub struct NamedConstant {
    /// Readable name.
    pub name: &'static str,
    /// Value.
    pub value: f64,
    /// Standard uncertainty; 0 for exact values and values derived from exact values only.
    pub uncertainty: f64,
    /// Unit, or `""` for a dimensionless constant.
    pub unit: &'static str,
}

macro_rules! named {
    ($name:expr, $value:expr, $unc:expr, $unit:expr $(,)?) => {
        NamedConstant {
            name: $name,
            value: $value,
            uncertainty: $unc,
            unit: $unit,
        }
    };
}

/// The main constants used, in MeV and fm units.
pub static TABLE: &[NamedConstant] = &[
    named!("hbar c", HBAR_C_MEV_FM, 0.0, "MeV fm"),
    named!(
        "fine-structure constant",
        FINE_STRUCTURE,
        FINE_STRUCTURE_UNC,
        "",
    ),
    named!(
        "e^2/(4 pi eps0)",
        COULOMB_MEV_FM,
        COULOMB_MEV_FM_UNC,
        "MeV fm"
    ),
    named!("Boltzmann constant", BOLTZMANN_MEV_PER_K, 0.0, "MeV/K"),
    named!(
        "atomic mass unit",
        ATOMIC_MASS_UNIT_MEV,
        ATOMIC_MASS_UNIT_MEV_UNC,
        "MeV",
    ),
    named!(
        "electron mass",
        ELECTRON_MASS_MEV,
        ELECTRON_MASS_MEV_UNC,
        "MeV",
    ),
    named!(
        "neutron mass",
        NEUTRON_MASS_MEV,
        NEUTRON_MASS_MEV_UNC,
        "MeV",
    ),
    named!("proton mass", PROTON_MASS_MEV, PROTON_MASS_MEV_UNC, "MeV"),
    named!(
        "deuteron mass",
        DEUTERON_MASS_MEV,
        DEUTERON_MASS_MEV_UNC,
        "MeV",
    ),
    named!("triton mass", TRITON_MASS_MEV, TRITON_MASS_MEV_UNC, "MeV"),
    named!("helion mass", HELION_MASS_MEV, HELION_MASS_MEV_UNC, "MeV"),
    named!("alpha mass", ALPHA_MASS_MEV, ALPHA_MASS_MEV_UNC, "MeV"),
];

#[cfg(test)]
mod tests {
    //! Physics checks: each test compares a constant with an independent relation or a
    //! published value. Sources are given in each test.
    use super::*;

    fn assert_close(actual: f64, expected: f64, tol: f64) {
        assert!(
            (actual - expected).abs() <= tol,
            "actual {actual}, expected {expected}, tolerance {tol}"
        );
    }

    #[test]
    fn hbar_c_matches_codata_value() {
        // CODATA 2022: ħc = 197.326 980 4... MeV fm (exact).
        assert_close(HBAR_C_MEV_FM, 197.326_980_4, 1.0e-7);
    }

    #[test]
    fn boltzmann_matches_codata_value() {
        // CODATA 2022: k = 8.617 333 262... × 10⁻⁵ eV/K (exact).
        assert_close(BOLTZMANN_MEV_PER_K * 1.0e6, 8.617_333_262e-5, 1.0e-14);
    }

    #[test]
    fn coulomb_constant_is_alpha_hbar_c() {
        // e²/(4πε₀) = 1.439 964 ... MeV fm.
        assert_close(COULOMB_MEV_FM, 1.439_964_5, 1.0e-7);
        // Independent check from 1/α = 137.035 999 177 (CODATA 2022).
        assert_close(1.0 / FINE_STRUCTURE, 137.035_999_177, 1.0e-8);
        // CODATA 2022 gives α a relative standard uncertainty of 1.6 × 10⁻¹⁰, and ħc is
        // exact, so e²/(4πε₀) has the same relative uncertainty.
        let rel = COULOMB_MEV_FM_UNC / COULOMB_MEV_FM;
        assert!((1.4e-10..1.7e-10).contains(&rel), "{rel}");
        let row = TABLE.iter().find(|c| c.name == "e^2/(4 pi eps0)").unwrap();
        assert!(row.uncertainty > 0.0);
    }

    #[test]
    fn masses_in_u_and_mev_agree() {
        // m[MeV] = m[u] × m_u c². The uncertainty of m_u c² (2.9e-7 MeV, relative 3.1e-10)
        // dominates, so the agreement must be within a few times that.
        let pairs = [
            (NEUTRON_MASS_U, NEUTRON_MASS_MEV),
            (PROTON_MASS_U, PROTON_MASS_MEV),
            (DEUTERON_MASS_U, DEUTERON_MASS_MEV),
            (TRITON_MASS_U, TRITON_MASS_MEV),
            (HELION_MASS_U, HELION_MASS_MEV),
            (ALPHA_MASS_U, ALPHA_MASS_MEV),
        ];
        for (u, mev) in pairs {
            let tol = 3.0 * u * ATOMIC_MASS_UNIT_MEV_UNC + 2.0e-6;
            assert_close(u * ATOMIC_MASS_UNIT_MEV, mev, tol);
        }
    }

    #[test]
    fn neutron_proton_mass_difference() {
        // CODATA 2022: m_n − m_p = 1.293 332 51(38) MeV.
        assert_close(NEUTRON_MASS_MEV - PROTON_MASS_MEV, 1.293_332_51, 1.0e-6);
    }

    #[test]
    fn light_nuclei_binding_energies() {
        // Nuclear binding energy B = Z m_p + N m_n − m_nucleus (bare masses, CODATA 2022).
        //
        // Reference: AME2020 (Wang et al., Chin. Phys. C 45 (2021) 030003) gives *atomic*
        // binding energies, from the mass excesses of ¹H, n and the atom:
        // ²H 2224.566, ³H 8481.798, ³He 7718.042, ⁴He 28295.662 keV.
        // Atomic B = nuclear B + (B_e(atom) − Z B_e(H)), with electron binding energies
        // B_e(H) = 13.598 eV and B_e(He) = 79.005 eV (NIST ionization energies).
        let b_e_h = 13.598e-3; // keV
        let b_e_he = 79.005e-3; // keV
        let b_d = PROTON_MASS_MEV + NEUTRON_MASS_MEV - DEUTERON_MASS_MEV;
        let b_t = PROTON_MASS_MEV + 2.0 * NEUTRON_MASS_MEV - TRITON_MASS_MEV;
        let b_h = 2.0 * PROTON_MASS_MEV + NEUTRON_MASS_MEV - HELION_MASS_MEV;
        let b_a = 2.0 * PROTON_MASS_MEV + 2.0 * NEUTRON_MASS_MEV - ALPHA_MASS_MEV;
        let tol = 5.0e-3; // keV
        assert_close(b_d * 1.0e3, 2_224.566, tol);
        assert_close(b_t * 1.0e3, 8_481.798, tol);
        assert_close(b_h * 1.0e3 + (b_e_he - 2.0 * b_e_h), 7_718.042, tol);
        assert_close(b_a * 1.0e3 + (b_e_he - 2.0 * b_e_h), 28_295.662, tol);
    }

    #[test]
    fn uncertainties_are_positive_and_small() {
        let rel = [
            FINE_STRUCTURE_UNC / FINE_STRUCTURE,
            ATOMIC_MASS_UNIT_MEV_UNC / ATOMIC_MASS_UNIT_MEV,
            ELECTRON_MASS_MEV_UNC / ELECTRON_MASS_MEV,
            NEUTRON_MASS_MEV_UNC / NEUTRON_MASS_MEV,
            PROTON_MASS_MEV_UNC / PROTON_MASS_MEV,
            DEUTERON_MASS_MEV_UNC / DEUTERON_MASS_MEV,
            TRITON_MASS_MEV_UNC / TRITON_MASS_MEV,
            HELION_MASS_MEV_UNC / HELION_MASS_MEV,
            ALPHA_MASS_MEV_UNC / ALPHA_MASS_MEV,
        ];
        for r in rel {
            assert!(r > 0.0 && r < 1.0e-9, "relative uncertainty {r}");
        }
    }

    #[test]
    fn table_names_are_unique_and_uncertainties_valid() {
        for (i, c) in TABLE.iter().enumerate() {
            assert!(TABLE[..i].iter().all(|d| d.name != c.name), "{}", c.name);
            assert!(c.value.is_finite() && c.uncertainty >= 0.0, "{}", c.name);
        }
        let hbarc = TABLE.iter().find(|c| c.name == "hbar c").unwrap();
        assert!((hbarc.value - HBAR_C_MEV_FM).abs() < f64::EPSILON * 200.0);
        assert_eq!(TABLE.len(), 12);
    }
}
