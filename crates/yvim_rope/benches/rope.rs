use criterion::{BenchmarkId, Criterion, black_box, criterion_group, criterion_main};
use yvim_rope::Rope;

fn bench_insert(c: &mut Criterion) {
    let mut group = c.benchmark_group("insert");
    for size in [1_000, 10_000, 100_000] {
        group.bench_with_input(BenchmarkId::new("rope_start", size), &size, |b, &size| {
            let rope = Rope::from_str(&"x".repeat(size));
            b.iter(|| rope.insert(0, black_box("inserted")))
        });
        group.bench_with_input(BenchmarkId::new("rope_middle", size), &size, |b, &size| {
            let rope = Rope::from_str(&"x".repeat(size));
            let mid = size / 2;
            b.iter(|| rope.insert(mid, black_box("inserted")))
        });
        group.bench_with_input(BenchmarkId::new("rope_end", size), &size, |b, &size| {
            let rope = Rope::from_str(&"x".repeat(size));
            b.iter(|| rope.insert(size, black_box("inserted")))
        });
        group.bench_with_input(BenchmarkId::new("string_start", size), &size, |b, &size| {
            let s = "x".repeat(size);
            b.iter(|| {
                let mut t = s.clone();
                t.insert_str(0, black_box("inserted"));
                t
            })
        });
    }
    group.finish();
}

fn bench_delete(c: &mut Criterion) {
    let mut group = c.benchmark_group("delete");
    for size in [1_000, 10_000, 100_000] {
        group.bench_with_input(BenchmarkId::new("rope_start", size), &size, |b, &size| {
            let rope = Rope::from_str(&"x".repeat(size));
            b.iter(|| rope.delete(0..100))
        });
        group.bench_with_input(BenchmarkId::new("rope_middle", size), &size, |b, &size| {
            let rope = Rope::from_str(&"x".repeat(size));
            let mid = size / 2;
            b.iter(|| rope.delete(mid..mid + 100))
        });
        group.bench_with_input(BenchmarkId::new("rope_end", size), &size, |b, &size| {
            let rope = Rope::from_str(&"x".repeat(size));
            b.iter(|| rope.delete(size.saturating_sub(100)..size))
        });
        group.bench_with_input(
            BenchmarkId::new("string_middle", size),
            &size,
            |b, &size| {
                let s = "x".repeat(size);
                b.iter(|| {
                    let mut t = s.clone();
                    let mid = size / 2;
                    t.replace_range(mid..mid + 100, "");
                    t
                })
            },
        );
    }
    group.finish();
}

fn bench_replace(c: &mut Criterion) {
    let mut group = c.benchmark_group("replace");
    for size in [1_000, 10_000, 100_000] {
        group.bench_with_input(BenchmarkId::new("rope_middle", size), &size, |b, &size| {
            let rope = Rope::from_str(&"x".repeat(size));
            let mid = size / 2;
            b.iter(|| rope.replace(mid..mid + 100, black_box("replaced")))
        });
    }
    group.finish();
}

fn bench_build(c: &mut Criterion) {
    c.bench_function("rope_from_str_1m", |b| {
        let text = "x".repeat(1_000_000);
        b.iter(|| Rope::from_str(black_box(&text)))
    });
}

criterion_group!(
    benches,
    bench_insert,
    bench_delete,
    bench_replace,
    bench_build
);
criterion_main!(benches);
