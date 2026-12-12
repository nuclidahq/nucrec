//! Benchmarks of level density evaluation. The Hauser–Feshbach engine calls ρ(Ex, J, π) for
//! every residual nucleus, energy bin, spin and parity, so this is a hot path.

// criterion's macros make public functions without docs.
#![allow(missing_docs)]

use criterion::{Criterion, criterion_group, criterion_main};
use nuc_core::{Energy, Nuclide, Parity, Spin, Uncertain};
use nuc_ld::{ConstantTemperature, LevelDensity};
use std::hint::black_box;

fn ctm() -> ConstantTemperature {
    let x = |v| Uncertain::exact(v).unwrap();
    ConstantTemperature::new(Nuclide::new(26, 56).unwrap(), x(1.3), x(0.4), x(9.0)).unwrap()
}

fn bench(c: &mut Criterion) {
    let m = ctm();
    c.bench_function("ctm total", |b| {
        b.iter(|| m.total(black_box(Energy::mev(5.0))));
    });
    // One energy bin of a decay calculation: all J ≤ 30 and both parities.
    c.bench_function("ctm spin-parity table (J <= 30)", |b| {
        b.iter(|| {
            let ex = black_box(Energy::mev(5.0));
            (0..=30)
                .flat_map(|j| [Parity::Plus, Parity::Minus].map(move |p| (j, p)))
                .map(|(j, p)| m.spin_parity(ex, Spin::integer(j), p))
                .sum::<f64>()
        });
    });
}

criterion_group!(benches, bench);
criterion_main!(benches);
