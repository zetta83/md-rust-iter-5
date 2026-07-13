use broken_app::{algo, sum_even};
use criterion::{criterion_group, criterion_main, BatchSize, BenchmarkId, Criterion, Throughput};
use std::hint::black_box;

/// Горячий путь: линейное суммирование чётных значений.
/// Покрывает малый вход и «большой» (1_000_000 элементов).
fn bench_sum_even(c: &mut Criterion) {
    let mut group = c.benchmark_group("sum_even");
    for &size in &[10_000u64, 100_000, 1_000_000] {
        let data: Vec<i64> = (0..size as i64).collect();
        group.throughput(Throughput::Elements(size));
        group.bench_with_input(BenchmarkId::from_parameter(size), &data, |b, data| {
            b.iter(|| sum_even(black_box(data)));
        });
    }
    group.finish();
}

/// Горячий путь: немемоизированный рекурсивный Фибоначчи.
/// Экспоненциальный рост числа вызовов виден уже на n=36 («большой» вход для этой функции).
fn bench_fib(c: &mut Criterion) {
    let mut group = c.benchmark_group("slow_fib");
    for &n in &[20u64, 28, 32, 36] {
        group.bench_with_input(BenchmarkId::from_parameter(n), &n, |b, &n| {
            b.iter(|| algo::slow_fib(black_box(n)));
        });
    }
    group.finish();
}

/// Горячий путь: O(n^2 log n) dedup (полный перебор + пересортировка на каждой вставке).
/// «Большой» вход (20_000 элементов) показывает квадратичный рост времени.
fn bench_dedup(c: &mut Criterion) {
    let mut group = c.benchmark_group("slow_dedup");
    for &size in &[1_000u64, 5_000, 10_000, 20_000] {
        let data: Vec<u64> = (0..size).flat_map(|n| [n, n]).collect();
        group.throughput(Throughput::Elements(size));
        group.bench_with_input(BenchmarkId::from_parameter(size), &data, |b, data| {
            b.iter_batched(
                || data.clone(),
                |v| {
                    let _ = algo::slow_dedup(black_box(&v));
                },
                BatchSize::SmallInput,
            );
        });
    }
    group.finish();
}

criterion_group!(benches, bench_sum_even, bench_fib, bench_dedup);
criterion_main!(benches);
