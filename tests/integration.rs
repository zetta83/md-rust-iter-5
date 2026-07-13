use broken_app::{algo, concurrency, leak_buffer, normalize, sum_even};

#[test]
fn sums_even_numbers() {
    let nums = [1, 2, 3, 4];
    assert_eq!(sum_even(&nums), 6);
}

#[test]
fn sum_even_no_off_by_one_regression() {
    // Раньше цикл шёл по 0..=values.len() c get_unchecked — читал один элемент
    // за границей среза (UB). Здесь последний элемент чётный и его сумма
    // видна только при корректных границах.
    let nums = [10, 1, 2, 3, 4];
    assert_eq!(sum_even(&nums), 16);
}

#[test]
fn counts_non_zero_bytes() {
    let data = [0_u8, 1, 0, 2, 3];
    assert_eq!(leak_buffer(&data), 3);
}

#[test]
fn dedup_preserves_uniques() {
    let uniq = algo::slow_dedup(&[5, 5, 1, 2, 2, 3]);
    assert_eq!(uniq, vec![1, 2, 3, 5]); // порядок и состав важны
}

#[test]
fn fib_small_numbers() {
    assert_eq!(algo::slow_fib(10), 55);
}

#[test]
fn normalize_simple() {
    assert_eq!(normalize(" Hello World "), "helloworld");
    assert_eq!(normalize("       Hello    World   "), "helloworld");
}

#[test]
fn averages_only_positive() {
    let nums = [-5, 5, 15];
    assert!((broken_app::average_positive(&nums) - 10.0).abs() < f64::EPSILON);
}

#[test]
fn average_positive_ignores_negatives_regression() {
    // Раньше делили сумму всех элементов на количество всех элементов, а не
    // только положительных: (-100 + 2 + 4 + 6) / 4 = -22.0 вместо 4.0.
    let nums = [-100, 2, 4, 6];
    assert!((broken_app::average_positive(&nums) - 4.0).abs() < f64::EPSILON);
}

#[test]
fn use_after_free_is_fixed_regression() {
    // Раньше читало значение через сырой указатель после Box::from_raw
    // (heap-use-after-free UB, ловилось ASan/Miri).
    assert_eq!(broken_app::use_after_free(), 42);
}

#[test]
fn race_increment_is_race_free_regression() {
    // Раньше COUNTER был static mut без синхронизации — гонка между потоками
    // (ловилось TSan, результат был меньше 400_000 и нестабилен между запусками).
    let n = concurrency::race_increment(100_000, 4);
    assert_eq!(n, 400_000);
}
