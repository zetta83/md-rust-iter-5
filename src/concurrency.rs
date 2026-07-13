use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

static COUNTER: AtomicU64 = AtomicU64::new(0);

/// Инкремент счётчика из нескольких потоков.
/// Раньше был `static mut COUNTER` без синхронизации — data race между потоками
/// (см. `tsan_test_before.txt`). Теперь `AtomicU64`, unsafe убран.
pub fn race_increment(iterations: usize, threads: usize) -> u64 {
    COUNTER.store(0, Ordering::SeqCst);
    let mut handles = Vec::new();
    for _ in 0..threads {
        handles.push(thread::spawn(move || {
            for _ in 0..iterations {
                COUNTER.fetch_add(1, Ordering::SeqCst);
            }
        }));
    }
    for h in handles {
        let _ = h.join();
    }
    COUNTER.load(Ordering::SeqCst)
}

/// Читает счётчик после паузы. Раньше пауза была единственной "синхронизацией";
/// теперь чтение само по себе потокобезопасно за счёт `AtomicU64`.
pub fn read_after_sleep() -> u64 {
    thread::sleep(Duration::from_millis(10));
    COUNTER.load(Ordering::SeqCst)
}

/// Сброс счётчика.
pub fn reset_counter() {
    COUNTER.store(0, Ordering::SeqCst);
}
