//! Benchmarks of the coupling coefficients, quadrature and Coulomb functions.
//! Hauser–Feshbach and angular distribution codes evaluate many of these per energy.

// criterion's macros make public functions without docs.
#![allow(missing_docs)]

use criterion::{Criterion, criterion_group, criterion_main};
use nuc_numerics::{
    GaussLegendre, clebsch_gordan, coulomb_phase, coulomb_waves, wigner_3j, wigner_6j,
};
use std::hint::black_box;
use std::num::NonZeroUsize;

fn bench(c: &mut Criterion) {
    c.bench_function("3j (j <= 30)", |b| {
        b.iter(|| wigner_3j(black_box(59), black_box(120), black_box(61), 1, -6, 5));
    });
    c.bench_function("Clebsch-Gordan (j <= 5)", |b| {
        b.iter(|| clebsch_gordan(black_box(10), 2, black_box(9), -1, 11, 1));
    });
    c.bench_function("6j (j = 20)", |b| {
        b.iter(|| wigner_6j(black_box(40), 40, 40, 40, 40, 40));
    });
    c.bench_function("Gauss-Legendre 64-point rule", |b| {
        b.iter(|| GaussLegendre::new(black_box(NonZeroUsize::new(64).unwrap())));
    });
    // Proton on a medium-mass target near the channel radius: outside the barrier (Steed).
    c.bench_function("Coulomb L <= 30, eta = 2, rho = 15", |b| {
        b.iter(|| coulomb_waves(black_box(2.0), black_box(15.0), 30));
    });
    // Low-energy alpha particle: deep in the barrier (inward integration).
    c.bench_function("Coulomb L <= 30, eta = 20, rho = 5", |b| {
        b.iter(|| coulomb_waves(black_box(20.0), black_box(5.0), 30));
    });
    c.bench_function("Coulomb phase L = 10", |b| {
        b.iter(|| coulomb_phase(black_box(10), black_box(3.0)));
    });
}

criterion_group!(benches, bench);
criterion_main!(benches);
