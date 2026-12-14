//! Presentation feedback on the RG DDS upper display.
use super::*;

// SAFETY: called on the rendering thread with the current EGL display and surface.
pub(super) unsafe fn before_swap(panel: &Panel) {
    use std::sync::atomic::Ordering::Relaxed;
    // EGL_ANDROID_get_frame_timestamps
    const EGL_TIMESTAMPS_ANDROID: i32 = 0x3430;
    const EGL_REQUESTED_PRESENT_TIME_ANDROID: i32 = 0x3434;
    const EGL_DISPLAY_PRESENT_TIME_ANDROID: i32 = 0x343a;
    type D = egl::types::EGLDisplay;
    type S = egl::types::EGLSurface;
    type NextId = unsafe extern "C" fn(D, S, *mut u64) -> u32;
    type ReadTimes = unsafe extern "C" fn(D, S, u64, i32, *const i32, *mut i64) -> u32;
    static STAMPS: std::sync::OnceLock<Option<(NextId, ReadTimes)>> = std::sync::OnceLock::new();
    static HANDLE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    static LATE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let d = panel.egl.display;
    let surface = panel.egl.surface();
    if let Some((next_id, read)) = STAMPS.get_or_init(|| {
        let a = panel
            .egl
            .egl
            .GetProcAddress(b"eglGetNextFrameIdANDROID\0".as_ptr().cast());
        let b = panel
            .egl
            .egl
            .GetProcAddress(b"eglGetFrameTimestampsANDROID\0".as_ptr().cast());
        if a.is_null() || b.is_null() {
            None
        } else {
            Some((
                std::mem::transmute::<_, NextId>(a),
                std::mem::transmute::<_, ReadTimes>(b),
            ))
        }
    }) {
        if HANDLE.swap(surface as usize, Relaxed) != surface as usize {
            let ok = panel
                .egl
                .egl
                .SurfaceAttrib(d, surface, EGL_TIMESTAMPS_ANDROID, 1)
                != 0;
            crate::dds::TIMING_OK.store(ok, Relaxed);
            LATE.store(0, Relaxed);
            log::info!("DDS timestamp support {ok}");
        }
        // Do not drain sparse output such as native 30 fps titles or cutscenes.
        static PREV: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let submitted = monotonic_micros();
        let dense = submitted.saturating_sub(PREV.swap(submitted, Relaxed)) < 24000;
        if !dense {
            LATE.store(0, Relaxed);
        }
        let mut id = 0;
        if crate::dds::TIMING_OK.load(Relaxed)
            && next_id(d, surface, &mut id) != 0
            && id > 10
            && id % 3 == 0
        {
            let mut result = [0i64; 2];
            let ok = read(
                d,
                surface,
                id - 7,
                2,
                [
                    EGL_REQUESTED_PRESENT_TIME_ANDROID,
                    EGL_DISPLAY_PRESENT_TIME_ANDROID,
                ]
                .as_ptr(),
                result.as_mut_ptr(),
            ) != 0;
            if !ok {
                crate::dds::TIMING_OK.store(false, Relaxed);
                log::warn!("DDS presentation timestamps unavailable");
            } else if result[1] <= result[0] || result[0] <= 0 {
                // Pending and invalid timestamps cannot establish a backlog.
                LATE.store(0, Relaxed);
            } else {
                let wait = (result[1] - result[0]) / 1000;
                let now = monotonic_micros();
                if dense
                    && wait > 34000
                    && wait < 53000
                    && now.saturating_sub(LAST.load(Relaxed)) > 2000000
                {
                    if LATE.fetch_add(1, Relaxed) >= 4 {
                        LAST.store(now, Relaxed);
                        LATE.store(0, Relaxed);
                        crate::dds::DRAIN.store(true, Relaxed);
                        log::info!("DDS requested queue recovery after {wait} us");
                    }
                } else {
                    LATE.store(0, Relaxed);
                }
            }
        }
    }
    // Let Android discard a stale queued frame if the new one is ready.
    type PresentTime =
        unsafe extern "C" fn(egl::types::EGLDisplay, egl::types::EGLSurface, i64) -> u32;
    static PRESENT: std::sync::OnceLock<Option<PresentTime>> = std::sync::OnceLock::new();
    if let Some(present) = PRESENT.get_or_init(|| {
        let ptr = panel
            .egl
            .egl
            .GetProcAddress(b"eglPresentationTimeANDROID\0".as_ptr().cast());
        if ptr.is_null() {
            None
        } else {
            Some(std::mem::transmute::<_, PresentTime>(ptr))
        }
    }) {
        present(
            panel.egl.display,
            panel.egl.surface(),
            monotonic_micros() as i64 * 1000,
        );
    }
}
