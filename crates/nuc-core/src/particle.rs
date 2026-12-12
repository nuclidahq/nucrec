//! Light particles: projectiles and ejectiles.

use crate::constants;
use crate::error::CoreError;
use crate::nuclide::Nuclide;
use crate::spin::{Parity, Spin};
use crate::units::Energy;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// A light particle that can be a projectile or an ejectile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Particle {
    /// Photon (γ).
    Photon,
    /// Neutron (n).
    Neutron,
    /// Proton (p).
    Proton,
    /// Deuteron (d, ²H nucleus).
    Deuteron,
    /// Triton (t, ³H nucleus).
    Triton,
    /// Helion (h, ³He nucleus).
    Helion,
    /// Alpha particle (a, ⁴He nucleus).
    Alpha,
}

impl Particle {
    /// All particles, in the order photon, n, p, d, t, h, a.
    pub const ALL: [Particle; 7] = [
        Self::Photon,
        Self::Neutron,
        Self::Proton,
        Self::Deuteron,
        Self::Triton,
        Self::Helion,
        Self::Alpha,
    ];

    /// One-letter symbol: g, n, p, d, t, h, a.
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Photon => "g",
            Self::Neutron => "n",
            Self::Proton => "p",
            Self::Deuteron => "d",
            Self::Triton => "t",
            Self::Helion => "h",
            Self::Alpha => "a",
        }
    }

    /// Charge number Z.
    pub const fn z(self) -> u32 {
        match self {
            Self::Photon | Self::Neutron => 0,
            Self::Proton | Self::Deuteron | Self::Triton => 1,
            Self::Helion | Self::Alpha => 2,
        }
    }

    /// Mass (baryon) number A.
    pub const fn a(self) -> u32 {
        match self {
            Self::Photon => 0,
            Self::Neutron | Self::Proton => 1,
            Self::Deuteron => 2,
            Self::Triton | Self::Helion => 3,
            Self::Alpha => 4,
        }
    }

    /// Neutron number N = A − Z.
    pub const fn n(self) -> u32 {
        self.a() - self.z()
    }

    /// Ground-state spin. For the photon this is 1, but a massless particle has only
    /// 2 of the 2J + 1 projections: use [`Particle::spin_states`] for statistical weights.
    pub const fn spin(self) -> Spin {
        match self {
            Self::Neutron | Self::Proton | Self::Triton | Self::Helion => Spin::from_two_j(1),
            Self::Photon | Self::Deuteron => Spin::integer(1),
            Self::Alpha => Spin::integer(0),
        }
    }

    /// Number of spin states, the factor g in the statistical weight of the particle
    /// (for example in detailed balance). It is 2J + 1 for the massive particles, and 2 for
    /// the photon: a massless spin-1 particle has only the two helicities ±1, as there is
    /// no rest frame for a longitudinal state (Blatt and Weisskopf, *Theoretical Nuclear
    /// Physics*, Wiley, 1952).
    pub const fn spin_states(self) -> u32 {
        match self {
            Self::Photon => 2,
            _ => self.spin().multiplicity(),
        }
    }

    /// Intrinsic parity. The photon has intrinsic parity −1; the light nuclei are 1/2⁺, 1⁺,
    /// 1/2⁺, 1/2⁺ and 0⁺.
    pub const fn parity(self) -> Parity {
        match self {
            Self::Photon => Parity::Minus,
            _ => Parity::Plus,
        }
    }

    /// Rest-mass energy of the bare particle (CODATA 2022).
    pub const fn mass(self) -> Energy {
        Energy::mev(match self {
            Self::Photon => 0.0,
            Self::Neutron => constants::NEUTRON_MASS_MEV,
            Self::Proton => constants::PROTON_MASS_MEV,
            Self::Deuteron => constants::DEUTERON_MASS_MEV,
            Self::Triton => constants::TRITON_MASS_MEV,
            Self::Helion => constants::HELION_MASS_MEV,
            Self::Alpha => constants::ALPHA_MASS_MEV,
        })
    }

    /// The nucleus of this particle, for particles with Z ≥ 1 (p, d, t, h, a).
    pub fn nuclide(self) -> Option<Nuclide> {
        Nuclide::new(self.z(), self.a()).ok()
    }
}

impl fmt::Display for Particle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.symbol())
    }
}

impl FromStr for Particle {
    type Err = CoreError;

    /// Reads the one-letter symbol or a common name (case ignored): `n`, `neutron`, `p`,
    /// `proton`, `d`, `deuteron`, `t`, `triton`, `h`, `he3`, `3he`, `helion`, `a`, `alpha`,
    /// `g`, `gamma`, `photon`.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "g" | "gamma" | "photon" => Ok(Self::Photon),
            "n" | "neutron" => Ok(Self::Neutron),
            "p" | "proton" => Ok(Self::Proton),
            "d" | "deuteron" => Ok(Self::Deuteron),
            "t" | "triton" => Ok(Self::Triton),
            "h" | "he3" | "3he" | "helion" => Ok(Self::Helion),
            "a" | "alpha" => Ok(Self::Alpha),
            _ => Err(CoreError::UnknownParticle(s.to_string())),
        }
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)] // exact values (stored constants, exact unit factors) are compared exactly
mod tests {
    use super::*;

    #[test]
    fn quantum_numbers() {
        // (symbol, Z, A, 2J, parity)
        let expected = [
            (Particle::Photon, "g", 0, 0, 2, Parity::Minus),
            (Particle::Neutron, "n", 0, 1, 1, Parity::Plus),
            (Particle::Proton, "p", 1, 1, 1, Parity::Plus),
            (Particle::Deuteron, "d", 1, 2, 2, Parity::Plus),
            (Particle::Triton, "t", 1, 3, 1, Parity::Plus),
            (Particle::Helion, "h", 2, 3, 1, Parity::Plus),
            (Particle::Alpha, "a", 2, 4, 0, Parity::Plus),
        ];
        for (p, sym, z, a, two_j, parity) in expected {
            assert_eq!(p.symbol(), sym);
            assert_eq!(p.to_string(), sym);
            assert_eq!((p.z(), p.a(), p.n()), (z, a, a - z));
            assert_eq!(p.spin().two_j(), two_j, "{p}");
            assert_eq!(p.parity(), parity, "{p}");
        }
        assert_eq!(Particle::ALL.len(), 7);
    }

    /// Statistical weights g: n, p, t, h 2 (spin ½); d 3 (spin 1); α 1 (spin 0); γ 2 (two
    /// helicities, the factor 2 in the Planck formula for black-body radiation).
    #[test]
    fn spin_states() {
        let expected = [
            (Particle::Photon, 2),
            (Particle::Neutron, 2),
            (Particle::Proton, 2),
            (Particle::Deuteron, 3),
            (Particle::Triton, 2),
            (Particle::Helion, 2),
            (Particle::Alpha, 1),
        ];
        for (p, g) in expected {
            assert_eq!(p.spin_states(), g, "{p}");
        }
    }

    #[test]
    fn spin_statistics() {
        // Fermions have half-integer spin and odd A; bosons integer spin and even A.
        for p in Particle::ALL {
            assert_eq!(p.spin().is_half_integer(), p.a() % 2 == 1, "{p}");
        }
    }

    #[test]
    fn masses_are_codata_values() {
        assert_eq!(Particle::Photon.mass(), Energy::ZERO);
        assert_eq!(Particle::Neutron.mass().as_mev(), 939.565_421_94);
        assert_eq!(Particle::Proton.mass().as_mev(), 938.272_089_43);
        assert_eq!(Particle::Deuteron.mass().as_mev(), 1_875.612_945);
        assert_eq!(Particle::Triton.mass().as_mev(), 2_808.921_136_68);
        assert_eq!(Particle::Helion.mass().as_mev(), 2_808.391_611_12);
        assert_eq!(Particle::Alpha.mass().as_mev(), 3_727.379_411_8);
    }

    #[test]
    fn triton_beta_decay_is_open() {
        // ³H → ³He + e⁻ + ν̄. The measured Q value is the atomic mass difference,
        // Q = M(³H) − M(³He) = 18.592 keV (Myers et al., PRL 114 (2015) 013003).
        // With bare masses: Q = m_t − m_h − m_e + (B_e(He) − B_e(H)), where the electron
        // binding energies are B_e(He) = 79.005 eV and B_e(H) = 13.598 eV.
        let q = Particle::Triton.mass()
            - Particle::Helion.mass()
            - Energy::mev(constants::ELECTRON_MASS_MEV)
            + Energy::ev(79.005 - 13.598);
        assert!((q.as_kev() - 18.592).abs() < 0.002, "{q}");
    }

    #[test]
    fn nuclides_of_charged_particles() {
        assert_eq!(Particle::Photon.nuclide(), None);
        assert_eq!(Particle::Neutron.nuclide(), None);
        assert_eq!(Particle::Proton.nuclide().unwrap().to_string(), "H1");
        assert_eq!(Particle::Deuteron.nuclide().unwrap().to_string(), "H2");
        assert_eq!(Particle::Triton.nuclide().unwrap().to_string(), "H3");
        assert_eq!(Particle::Helion.nuclide().unwrap().to_string(), "He3");
        assert_eq!(Particle::Alpha.nuclide().unwrap().to_string(), "He4");
    }

    #[test]
    fn parsing() {
        let cases = [
            ("g", Particle::Photon),
            ("gamma", Particle::Photon),
            ("photon", Particle::Photon),
            ("n", Particle::Neutron),
            ("Neutron", Particle::Neutron),
            ("p", Particle::Proton),
            ("proton", Particle::Proton),
            ("d", Particle::Deuteron),
            ("deuteron", Particle::Deuteron),
            ("t", Particle::Triton),
            ("triton", Particle::Triton),
            ("h", Particle::Helion),
            ("He3", Particle::Helion),
            ("3he", Particle::Helion),
            ("helion", Particle::Helion),
            ("a", Particle::Alpha),
            (" ALPHA ", Particle::Alpha),
        ];
        for (text, p) in cases {
            assert_eq!(text.parse::<Particle>().unwrap(), p, "{text}");
        }
        assert_eq!(
            "x".parse::<Particle>(),
            Err(CoreError::UnknownParticle("x".into()))
        );
    }

    #[test]
    fn serde_round_trip() {
        for p in Particle::ALL {
            let json = serde_json::to_string(&p).unwrap();
            assert_eq!(serde_json::from_str::<Particle>(&json).unwrap(), p);
        }
    }
}
