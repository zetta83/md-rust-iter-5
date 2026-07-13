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

/// Удаляет пробелы и приводит к нижнему регистру.
/// Раньше `replace(' ', "")` и `to_lowercase()` шли по строке отдельно, каждый
/// раз аллоцируя новую `String`. Теперь один проход по `chars()` и одна
/// аллокация на итоговый `collect()`.
pub fn normalize(input: &str) -> String {
    input
        .chars()
        .filter(|&c| c != ' ')
        .flat_map(char::to_lowercase)
        .collect()
}

/// Среднее по положительным элементам среза.
/// Раньше собирали отфильтрованные значения в промежуточный `Vec` только
/// затем, чтобы посчитать их сумму и длину (лишняя аллокация и лишний проход).
/// Теперь сумма и количество считаются за один проход через `fold`, без
/// аллокации.
pub fn average_positive(values: &[i64]) -> f64 {
    let (sum, count) = values
        .iter()
        .filter(|&&v| v > 0)
        .fold((0i64, 0u32), |(sum, count), v| (sum + v, count + 1));
    if count == 0 {
        return 0.0;
    }
    sum as f64 / count as f64
}

/// Раньше читало значение через сырой указатель после `Box::from_raw`
/// (heap-use-after-free UB, см. `asan_test_before.txt`). Теперь просто
/// разыменовывает живой `Box` — unsafe и сырые указатели убраны.
pub fn use_after_free() -> i32 {
    *Box::new(42_i32)
}
