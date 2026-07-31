use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;
use taskrs_core::GestionnaireTaches;

fn preparer_gestionnaire(nombre_de_taches: u32) -> GestionnaireTaches {
    let mut gestionnaire = GestionnaireTaches::new();
    for i in 0..nombre_de_taches {
        gestionnaire
            .ajouter(&format!("Tâche numéro {}", i), 3)
            .unwrap();
    }
    gestionnaire
}

fn benchmark_terminer(c: &mut Criterion) {
    let mut gestionnaire = preparer_gestionnaire(10_000);

    c.bench_function("terminer une tâche parmi 10 000", |b| {
        b.iter(|| gestionnaire.terminer(black_box(9_999)))
    });
}

fn benchmark_ajouter(c: &mut Criterion) {
    c.bench_function("ajouter 1 000 tâches", |b| {
        b.iter(|| preparer_gestionnaire(black_box(1_000)))
    });
}

criterion_group!(benches, benchmark_terminer, benchmark_ajouter);
criterion_main!(benches);
