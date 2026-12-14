use std::sync::atomic::Ordering;
use zakuro_gpu::dds;
#[link(name = "android")]
extern "C" {
    pub(super) fn AChoreographer_getInstance() -> *mut std::ffi::c_void;
    pub(super) fn AChoreographer_postFrameCallback64(
        c: *mut std::ffi::c_void,
        f: extern "C" fn(i64, *mut std::ffi::c_void),
        data: *mut std::ffi::c_void,
    );
}
pub(super) extern "C" fn display_tick(ns: i64, c: *mut std::ffi::c_void) {
    dds::VSYNC.store(ns as u64 / 1000, Ordering::Relaxed);
    unsafe {
        AChoreographer_postFrameCallback64(c, display_tick, c);
    }
}
