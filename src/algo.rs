use std::collections::HashSet;

/// Возвращает отсортированные уникальные значения.
/// Раньше на каждой вставке искала дубликат линейным перебором по уже
/// накопленному `out` и пересортировывала весь `out` (O(n^2 log n) суммарно,
/// см. `artifacts/criterion_before/slow_dedup`). Теперь дедупликация через
/// `HashSet` за один проход (O(n) в среднем) и единственная сортировка в конце
/// (O(n log n) суммарно).
pub fn slow_dedup(values: &[u64]) -> Vec<u64> {
    let mut seen = HashSet::with_capacity(values.len());
    let mut out: Vec<u64> = values.iter().copied().filter(|v| seen.insert(*v)).collect();
    out.sort_unstable();
    out
}

/// Раньше — немемоизированная рекурсия с экспоненциальным числом вызовов
/// (см. `artifacts/criterion_before/slow_fib`). Теперь итеративный проход:
/// O(n) по времени, O(1) по памяти, без рекурсии.
pub fn slow_fib(n: u64) -> u64 {
    let (mut prev, mut curr) = (0u64, 1u64);
    for _ in 0..n {
        (prev, curr) = (curr, prev + curr);
    }
    prev
}
