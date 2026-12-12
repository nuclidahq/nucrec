//! Benchmarks of core value types used in input handling and inner loops.

// criterion's macros make public functions without docs.
#![allow(missing_docs)]

use criterion::{Criterion, criterion_group, criterion_main};
use nuc_core::{Nuclide, Spin};
use std::hint::black_box;

fn bench(c: &mut Criterion) {
    c.bench_function("parse nuclide names", |b| {
        b.iter(|| {
            ["Fe56", "56Fe", "Am242m", "U-235"]
                .iter()
                .map(|n| black_box(n).parse::<Nuclide>().unwrap().za())
                .sum::<u32>()
        });
    });
    c.bench_function("spin coupling 7/2 x 9/2", |b| {
        b.iter(|| {
            black_box(Spin::from_two_j(7))
                .couple(black_box(Spin::from_two_j(9)))
                .count()
        });
    });
}

criterion_group!(benches, bench);
criterion_main!(benches);
