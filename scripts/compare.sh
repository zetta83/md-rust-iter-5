#!/usr/bin/env bash
set -euo pipefail

# Пример сравнения бенчмарков (до/после).
cargo bench --bench baseline > artifacts/baseline_before.txt
# После оптимизаций запустите ещё раз и сохраните в baseline_after.txt

# Основные бенчмарки (criterion): консольный вывод + CSV/HTML-отчёт с графиками.
# Criterion сам хранит "before" под названием baseline "new" в target/criterion,
# поэтому копируем сохранённый отчёт в artifacts/, т.к. target/ не версионируется.
cargo bench --bench criterion > artifacts/criterion_before.txt
rm -rf artifacts/criterion_before
cp -r target/criterion artifacts/criterion_before
# После оптимизаций: cargo bench --bench criterion > artifacts/criterion_after.txt
# и cp -r target/criterion artifacts/criterion_after
