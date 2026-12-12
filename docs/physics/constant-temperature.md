# Constant-temperature level density

Code: `nuc_ld::ConstantTemperature` (`crates/nuc-ld/src/ctm.rs`). Catalog id: `ctm`.
Python: `nucrec.ConstantTemperature`.

## Equations

Total level density, in MeV⁻¹, at excitation energy \\(E_x\\) (MeV):

\\[
\rho(E_x) = \frac{1}{T} \exp\left(\frac{E_x - E_0}{T}\right) \quad (E_x \ge 0),
\qquad \rho(E_x) = 0 \quad (E_x < 0)
\\]

Level density for spin \\(J\\) and parity \\(\pi\\), with the
[spin distribution](spin-distribution.md) \\(R(J)\\) and equal densities for the two parities:

\\[
\rho(E_x, J, \pi) = \tfrac12 \\, R(J) \\, \rho(E_x)
\\]

Two results follow from the equations and are used as checks:

- The cumulative number of levels, with \\(N(0) = 0\\):
  \\(N(E_x) = \exp\left((E_x - E_0)/T\right) - \exp(-E_0/T)\\).
- The nuclear temperature is \\(T = \left(d \ln\rho / dE_x\right)^{-1}\\), a constant.

In this phase \\(\sigma^2\\) does not depend on energy. The matching of this model to a Fermi-gas
model at higher energies comes in a later phase.

## Parameters

| Name | Unit | Meaning | Condition |
|---|---|---|---|
| `T` | MeV | nuclear temperature | \\(T > 0\\) |
| `E0` | MeV | energy shift | — |
| `sigma2` | — | spin cut-off parameter squared | \\(\sigma^2 > 0\\) |

Each parameter can have an uncertainty. The model uses the central values. Uncertainties are
propagated by sampling parameter sets (ADR 0007).

## Reference

- A. Gilbert and A. G. W. Cameron, Can. J. Phys. 43 (1965) 1446.

## Checks in the tests

| Check | Independent reference |
|---|---|
| \\(d \ln\rho / dE_x = 1/T\\) (central difference, \\(h\\) = 1 keV) | Definition of the nuclear temperature (Gilbert and Cameron 1965) |
| \\(\int_0^{E_x} \rho \\, dE = N(E_x)\\) to \\(10^{-10}\\) (Simpson's rule) | Closed form of \\(N(E_x)\\) above |
| \\(\rho = 0\\) below the ground state | No levels below the ground state |
| \\(\rho(E_x, J, +) = \rho(E_x, J, -)\\); zero for the wrong kind of \\(J\\) | Parity equipartition; \\(J\\) integer for even \\(A\\) |
| \\(\sum_{J,\pi} \rho(E_x, J, \pi) / \rho(E_x) = 1 + 1/(24\sigma^2)\\) for even \\(A\\) | Euler–Maclaurin sum of \\(R(J)\\) |
| The same formulas computed again in the Python tests | The equations on this page |

The model also passes the `LevelDensity` contract tests (ADR 0012).
