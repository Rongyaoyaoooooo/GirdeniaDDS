//! RG DDS input scheduling on the Android monotonic clock.
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64};
use std::time::{Duration, Instant};

pub static ENABLE: AtomicBool = AtomicBool::new(false);
pub static DRAIN: AtomicBool = AtomicBool::new(false);
pub static TIMING_OK: AtomicBool = AtomicBool::new(false);
pub static VSYNC: AtomicU64 = AtomicU64::new(0);
pub static PHASE: AtomicI64 = AtomicI64::new(-1);

fn us() -> u64 {
    let mut t = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    unsafe {
        libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut t);
    }
    t.tv_sec as u64 * 1000000 + t.tv_nsec as u64 / 1000
}

pub fn schedule(
    mut next: Instant,
    now: Instant,
    frame: Duration,
    behind: bool,
    warmup: &mut u32,
) -> Instant {
    use std::sync::atomic::Ordering::Relaxed;
    let mut phase = PHASE.load(Relaxed);
    if behind {
        *warmup = 50;
    }
    if phase >= 0 && *warmup > 0 {
        // First allow the old queue to empty before moving toward the late sample.
        phase = 13700;
        *warmup -= 1;
    }
    if DRAIN.swap(false, Relaxed) && phase >= 0 && !behind {
        next += frame;
    }
    if phase >= 0 && !behind {
        let tick = VSYNC.load(Relaxed);
        let elapsed = us().saturating_sub(tick);
        if tick > 0 && elapsed < 50000 {
            // RG DDS panel 60.08Hz. Nudge the next input sample, never busy wait.
            let ahead = next.saturating_duration_since(now).as_micros() as i64;
            let error = crate::dds_timing::correction(phase, elapsed as i64 + ahead);
            let nudge = Duration::from_micros(error.unsigned_abs());
            next = if error >= 0 {
                next + nudge
            } else {
                next - nudge
            };
        }
    }

    next
}
