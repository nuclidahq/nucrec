# Data sources

This page lists the input data from SPEC §7.2: where each source comes from, how it is fetched,
and its terms of use. It also lists the EXFOR benchmark set (SPEC §9).

## How terms matter here

nucrec downloads data when it needs them and keeps them only in an optional cache (SPEC §7.1).
The repository holds no copies of the data. Terms therefore matter in three places:

1. **Fetching:** automated download must be allowed (rate limits, user agent).
2. **Redistribution:** the optional offline bundle and small test fixtures copy data. They need a
   licence that allows this, and they keep the source's attribution.
3. **Citation:** each record keeps its provenance, so that produced libraries and papers can cite
   the original evaluations.

## Status of each source

"Confirmed" means that a maintainer read the terms on the provider's own page, with the date.
"To confirm" means that the terms below come from secondary information and must be read on the
provider's page before the adapter is written (Phase 1) and before any data are redistributed.

| Quantity | Source | Access | Terms of use | Status |
|---|---|---|---|---|
| Masses | AME2020: W. J. Huang et al., Chin. Phys. C 45 (2021) 030002; M. Wang et al., Chin. Phys. C 45 (2021) 030003 | Fixed-width ASCII files (`mass_1.mas20` and others) from the Atomic Mass Data Center (IAEA) and ANL | The two papers are open access under CC BY 3.0. The data center asks users to cite the papers, not the files. No licence for the files themselves found yet | To confirm |
| Ground-state properties, half-lives | NUBASE2020: F. G. Kondev et al., Chin. Phys. C 45 (2021) 030001 | ASCII file from the Atomic Mass Data Center | As AME2020 | To confirm |
| Discrete levels, gamma branching, decay data | ENSDF (NNDC, Brookhaven) | Full archive as zip files, DOI 10.18139/nndc.ensdf/1845010; per-nuclide CSV from the IAEA LiveChart API | The NNDC archive page gives a DOI and no licence; the ENSDF citation guidelines must be read. LiveChart API terms not yet read | Archive page read 2026-12-12 (no licence stated); terms to confirm |
| Abundances | CIAAW, "Isotopic compositions of the elements 2024" (IUPAC) | HTML table at ciaaw.org; no file or API | Page says: "This Table can be cited as follows: CIAAW. Isotopic compositions of the elements 2024. Available online at www.ciaaw.org." No reuse licence stated | Page read 2026-12-12; reuse terms to confirm |
| Average resonance data (D0, ⟨Γγ⟩), where no primary source | RIPL-3: R. Capote et al., Nucl. Data Sheets 110 (2009) 3107 | Files from the IAEA RIPL-3 site | Not yet read | To confirm |
| Deformations | Measured B(E2) compilations; HFB / BSkG theory tables | To be chosen in Phase 2 | Not yet read | To confirm |
| Theory masses, fission barriers, microscopic level densities and strength functions | Published tables from their authors (for example BRUSLIB, Brussels) | Files from the authors' sites | Not yet read | To confirm |
| Resonance parameters, thermal values | Evaluated resonance compilations | To be chosen in Phase 6 | Not yet read | To confirm |
| Experimental reaction data | EXFOR: N. Otuka et al., Nucl. Data Sheets 120 (2014) 272 | EXFOR Master File (Git repositories) and the IAEA Data Explorer REST API | Reported to be CC BY 4.0 for the Master File, with the request to give the EXFOR version and cite the reference above | To confirm |

When a row is confirmed, record the URL, the date and the exact terms in this table, in the same
pull request.

## Rules for adapters

- An adapter never needs a password or a personal account. A source that needs one is optional
  and the user supplies the file.
- An adapter sends a generic user agent with the project name and URL, no personal details.
- Each record keeps its provenance: source, version, URL or DOI, retrieval date.
- No data are put in the repository, except small test fixtures from sources whose licence allows
  it. Each fixture names its source and licence next to it.

## EXFOR benchmark set

Targets from SPEC §9: they cover a structural material, a closed-shell nucleus, an odd-A medium
nucleus and the main actinides. Incident neutrons from 1 keV to 30 MeV.

| Target | Why | Quantities | First used in |
|---|---|---|---|
| ⁵⁶Fe | Structural material; strong inelastic levels | σ_tot, elastic dσ/dΩ, (n,n′) to the first 2⁺ level, (n,2n), (n,p), (n,α), (n,γ) | Phases 2–4 |
| ⁹³Nb | Odd-A, medium mass; dosimetry reactions | σ_tot, elastic dσ/dΩ, (n,2n) to ground and isomer, (n,γ), (n,α), emission spectra | Phases 2–4 |
| ²⁰⁸Pb | Doubly magic; tests the optical model and pre-equilibrium | σ_tot, elastic dσ/dΩ, (n,n′), (n,2n), (n,xn) spectra | Phases 2–4 |
| ²³⁸U | Fertile actinide; deformed (coupled channels) | σ_tot, elastic and inelastic to rotational levels, (n,γ), (n,f), (n,2n), ν̄, prompt fission neutron spectrum | Phases 5, 7 |
| ²³⁵U | Fissile actinide | (n,f), (n,γ), ν̄, prompt fission neutron spectrum | Phase 7 |
| ²³⁹Pu | Fissile actinide | (n,f), (n,γ), ν̄, prompt fission neutron spectrum | Phase 7 |

Selection of data sets (Phase 1, by a script, reviewed by a physicist):

- Only data sets with uncertainties, and with the reaction, quantity and energies given in
  EXFOR codes (no free-text-only entries).
- Ratio data only when the standard in the denominator is available from the standards
  evaluation, and the conversion is recorded.
- The list of selected EXFOR entry and subentry numbers, with the EXFOR version, is kept in the
  repository, so that every comparison can be repeated.
- Benchmarks are for validation. Data used to calibrate parameters are kept in a separate list,
  so that no data set is used for both in one study.
