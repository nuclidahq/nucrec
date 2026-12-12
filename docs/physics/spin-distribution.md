# Spin distribution

Code: `nuc_ld::spin_distribution` (`crates/nuc-ld/src/spin_dist.rs`).

## Equation

The fraction of levels with total angular momentum \\(J\\), for a spin cut-off parameter
\\(\sigma^2\\) (dimensionless, \\(\sigma^2 > 0\\)):

\\[
R(J) = \frac{2J + 1}{2\sigma^2} \exp\left(-\frac{(J + \tfrac12)^2}{2\sigma^2}\right)
\\]

\\(J\\) is an integer for even mass number \\(A\\) and a half-integer for odd \\(A\\). The models
give zero for the wrong kind of \\(J\\).

With \\(x = J + \tfrac12\\), \\(R\\) is \\(x/\sigma^2 \exp(-x^2/2\sigma^2)\\). This is a
probability density in \\(x\\) whose integral from 0 to \\(\infty\\) is 1. The sum over \\(J\\) is
a quadrature of that integral, so it is 1 for large \\(\sigma^2\\).

## References

- T. Ericson, Adv. Phys. 9 (1960) 425.
- A. Gilbert and A. G. W. Cameron, Can. J. Phys. 43 (1965) 1446.

## Checks in the tests

| Check | Independent reference |
|---|---|
| Integer \\(J\\): \\(\sum_J R(J) = 1 + 1/(24\sigma^2)\\) to \\(10^{-4}\\), for \\(\sigma^2\\) = 10, 20, 50 | Euler–Maclaurin formula (Abramowitz and Stegun, ch. 23), midpoint nodes \\(x = \tfrac12, \tfrac32, \dots\\) |
| Half-integer \\(J\\): \\(\sum_J R(J) = 1 - 1/(12\sigma^2)\\) to \\(10^{-4}\\) | Euler–Maclaurin formula, nodes \\(x = 1, 2, \dots\\) |
| The most probable spin is near \\(J = \sigma - \tfrac12\\) | \\(dR/dx = 0\\) at \\(x = \sigma\\) (Ericson 1960) |
