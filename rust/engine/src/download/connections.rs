//! Process-wide connection cap per host, and the connection count a progressive download ramps to.

use crate::http::host_of;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, PoisonError};
use std::time::Duration;

// Keep the former single-stream maximum even when jobs share a host.
pub(super) const MAX: usize = 4;
// Ignore small fluctuations when deciding whether another connection pays for itself.
const GAIN: f64 = 1.10;
/// Open permits per host. A host is removed when its count returns to zero, so idle hosts cost nothing.
static HELD: Mutex<BTreeMap<String, usize>> = Mutex::new(BTreeMap::new());
static RELEASED: Condvar = Condvar::new();
// Cancellation sets a flag without notifying the permit queue.
const POLL: Duration = Duration::from_millis(50);

/// One progressive request's slot on a host. Dropping it frees the slot.
pub(super) struct Permit {
    host: String,
}

impl Drop for Permit {
    fn drop(&mut self) {
        let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(n) = held.get_mut(&self.host) {
            *n -= 1;
            if *n == 0 {
                held.remove(&self.host);
            }
        }
        drop(held);
        RELEASED.notify_all();
    }
}

/// A slot on `url`'s host, or `None` once `cancel` or `stop` is set (the request must not start).
/// Blocks while the host is at `MAX`.
pub(super) fn acquire(url: &str, cancel: &AtomicBool, stop: &AtomicBool) -> Option<Permit> {
    let host = host_of(url).to_ascii_lowercase();
    let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
    loop {
        if cancel.load(Ordering::Relaxed) || stop.load(Ordering::Relaxed) {
            return None;
        }
        if held.get(&host).copied().unwrap_or(0) < MAX {
            *held.entry(host.clone()).or_default() += 1;
            return Some(Permit { host });
        }
        held = RELEASED.wait_timeout(held, POLL).unwrap_or_else(PoisonError::into_inner).0;
    }
}

/// Connections for one progressive download: starts at 2, probes 3, then 4 only if 3 gained `GAIN`.
pub(super) struct Ramp {
    workers: usize,
    /// Throughput at `workers - 1`, the count to fall back to. `None` until the first productive window.
    base: Option<f64>,
    /// Once settled the count never changes again. Re-probing on a noisy window would flap the sockets.
    settled: bool,
}

impl Ramp {
    pub(super) fn new() -> Self {
        Ramp { workers: 2, base: None, settled: false }
    }

    pub(super) fn workers(&self) -> usize {
        self.workers
    }

    /// Feed one window measured at `workers()` connections: `elapsed` and `bytes` are that window's
    /// deltas and must not overlap the previous window. Windows with no bytes or no time are ignored.
    pub(super) fn sample(&mut self, elapsed: Duration, bytes: u64) {
        if self.settled || bytes == 0 || elapsed.is_zero() {
            return;
        }
        let rate = bytes as f64 / elapsed.as_secs_f64();
        match self.base {
            None => {
                self.base = Some(rate);
                self.workers = 3;
            }
            Some(base) if rate > base * GAIN => {
                self.base = Some(rate);
                if self.workers == MAX {
                    self.settled = true;
                } else {
                    self.workers += 1;
                }
            }
            // Plateau or drop: the probe did not pay, so go back to the last count that did.
            Some(_) => {
                self.workers -= 1;
                self.settled = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MB: u64 = 1_000_000;

    fn secs(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    #[test]
    fn ramp_grows_while_each_probe_gains_over_ten_percent() {
        let mut r = Ramp::new();
        assert_eq!(r.workers(), 2);
        r.sample(secs(1), MB);
        assert_eq!(r.workers(), 3);
        r.sample(secs(1), MB * 3 / 2);
        assert_eq!(r.workers(), 4);
        r.sample(secs(1), MB * 2);
        assert_eq!(r.workers(), MAX);
        r.sample(secs(1), MB * 100);
        assert_eq!(r.workers(), MAX);
    }

    #[test]
    fn ramp_settles_on_plateau_or_drop_and_does_not_flap() {
        // 5% at 3 connections is under the bar: back to 2, then nothing moves it.
        let mut r = Ramp::new();
        r.sample(secs(1), MB);
        r.sample(secs(1), MB * 105 / 100);
        assert_eq!(r.workers(), 2);
        r.sample(secs(1), MB * 10);
        assert_eq!(r.workers(), 2);

        // A drop at 4 connections falls back to 3, the last count that gained.
        let mut r = Ramp::new();
        r.sample(secs(1), MB);
        r.sample(secs(1), MB * 3 / 2);
        r.sample(secs(1), MB);
        assert_eq!(r.workers(), 3);
        r.sample(secs(1), MB * 10);
        assert_eq!(r.workers(), 3);
    }

    #[test]
    fn ramp_ignores_windows_without_bytes_or_time() {
        let mut r = Ramp::new();
        r.sample(Duration::ZERO, MB);
        r.sample(secs(1), 0);
        assert_eq!(r.workers(), 2);
        r.sample(secs(1), MB);
        assert_eq!(r.workers(), 3);
    }

    #[test]
    fn host_caps_are_per_host_and_ignore_url_case() {
        let (cancel, stop) = (AtomicBool::new(false), AtomicBool::new(false));
        let mut held = vec![acquire("https://Caps-A.test/1", &cancel, &stop).unwrap()];
        held.extend((1..MAX).map(|_| acquire("https://caps-a.test/2", &cancel, &stop).unwrap()));
        assert_eq!(held.len(), MAX);
        std::thread::scope(|s| {
            let other = s.spawn(|| acquire("https://caps-b.test/", &cancel, &stop));
            let deadline = std::time::Instant::now() + secs(3);
            while !other.is_finished() && std::time::Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(5));
            }
            cancel.store(true, Ordering::Relaxed);
            drop(held);
            assert!(other.join().unwrap().is_some());
        });
    }

    #[test]
    fn full_host_waits_until_cancelled_or_stopped() {
        let (cancel, stop) = (AtomicBool::new(false), AtomicBool::new(false));
        let full: Vec<Permit> = (0..MAX).map(|_| acquire("https://wait.test/a", &cancel, &stop).unwrap()).collect();
        std::thread::scope(|s| {
            let waiter = s.spawn(|| acquire("https://wait.test/b", &cancel, &stop));
            std::thread::sleep(Duration::from_millis(100));
            assert!(!waiter.is_finished(), "a full host must keep the waiter blocked");
            cancel.store(true, Ordering::Relaxed);
            assert!(waiter.join().unwrap().is_none());
        });
        cancel.store(false, Ordering::Relaxed);
        std::thread::scope(|s| {
            let waiter = s.spawn(|| acquire("https://wait.test/c", &cancel, &stop));
            std::thread::sleep(Duration::from_millis(100));
            stop.store(true, Ordering::Relaxed);
            assert!(waiter.join().unwrap().is_none());
        });
        drop(full);
    }

    #[test]
    fn release_wakes_a_waiter_and_prunes_the_host() {
        let (cancel, stop) = (AtomicBool::new(false), AtomicBool::new(false));
        let mut held: Vec<Permit> = (0..MAX).map(|_| acquire("https://rel.test/", &cancel, &stop).unwrap()).collect();
        let got = std::thread::scope(|s| {
            let waiter = s.spawn(|| acquire("https://rel.test/", &cancel, &stop));
            std::thread::sleep(Duration::from_millis(50));
            held.pop();
            waiter.join().unwrap()
        });
        assert!(got.is_some());
        assert_eq!(HELD.lock().unwrap()["rel.test"], MAX);
        drop(got);
        held.clear();
        assert!(!HELD.lock().unwrap().contains_key("rel.test"));
    }
}
