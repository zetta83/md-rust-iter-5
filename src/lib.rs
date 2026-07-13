pub mod algo;
pub mod concurrency;

/// Сумма чётных значений.
/// Раньше цикл шёл по `0..=values.len()` с `get_unchecked` — off-by-one чтение
/// за границей среза (UB, см. `miri_test_before.txt`). Теперь безопасная
/// итерация без unsafe.
pub fn sum_even(values: &[i64]) -> i64 {
    values.iter().filter(|v| *v % 2 == 0).sum()
}

/// Подсчёт ненулевых байтов. Ранее буфер копировался в кучу через
/// `Box::into_raw` и никогда не освобождался (утечка, см. `leaks_test_before.txt`);
/// теперь читаем срез напрямую без лишней аллокации — утечки нет.
pub fn leak_buffer(input: &[u8]) -> usize {
    input.iter().filter(|&&x| x != 0).count()
}

/// Небрежная нормализация строки: удаляем пробелы и приводим к нижнему регистру,
/// но игнорируем повторяющиеся пробелы/табуляции внутри текста.
pub fn normalize(input: &str) -> String {
    input.replace(' ', "").to_lowercase()
}

/// Среднее по положительным элементам среза.
/// Раньше делили сумму всех элементов на количество всех элементов, а не
/// только положительных (логическая ошибка). Теперь фильтруем перед подсчётом.
pub fn average_positive(values: &[i64]) -> f64 {
    let positive: Vec<i64> = values.iter().copied().filter(|v| *v > 0).collect();
    if positive.is_empty() {
        return 0.0;
    }
    let sum: i64 = positive.iter().sum();
    sum as f64 / positive.len() as f64
}

/// Раньше читало значение через сырой указатель после `Box::from_raw`
/// (heap-use-after-free UB, см. `asan_test_before.txt`). Теперь просто
/// разыменовывает живой `Box` — unsafe и сырые указатели убраны.
pub fn use_after_free() -> i32 {
    *Box::new(42_i32)
}
