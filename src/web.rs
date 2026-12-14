//! Narrow browser ABI. The host borrows the output pixels until the next
//! frame and writes editor JSON only into an explicitly sized staging buffer.
use crate::{level::Level, sound::SAMPLES, App};
use std::cell::RefCell;
thread_local! {
    static APP:RefCell<App>=RefCell::default();
    static BUFFER:RefCell<Vec<u8>>=RefCell::default();
}

#[no_mangle]
pub extern "C" fn frame(dt: f32, w: i32, h: i32, buttons: u32, x: f32, y: f32) -> *const u8 {
    APP.with_borrow_mut(|app| {
        app.frame(dt, w.clamp(320, 768), h.clamp(288, 600), buttons, x, y);
        app.screen.pixels.as_ptr()
    })
}
#[no_mangle]
pub extern "C" fn mode() -> u32 {
    APP.with_borrow(App::mode)
}
#[no_mangle]
pub extern "C" fn actions() -> u32 {
    APP.with_borrow(|a| a.actions)
}
#[no_mangle]
pub extern "C" fn sounds() -> u32 {
    APP.with_borrow(|a| a.sounds)
}
#[no_mangle]
pub extern "C" fn wav(id: usize) -> *const u8 {
    SAMPLES[id].0.as_ptr()
}
#[no_mangle]
pub extern "C" fn wav_len(id: usize) -> usize {
    SAMPLES[id].0.len()
}
#[no_mangle]
pub extern "C" fn volume(id: usize) -> f32 {
    SAMPLES[id].1
}
#[no_mangle]
pub extern "C" fn input_buffer(len: usize) -> *mut u8 {
    BUFFER.with_borrow_mut(|data| {
        data.resize(len, 0);
        data.as_mut_ptr()
    })
}
#[no_mangle]
pub extern "C" fn play_custom() -> bool {
    BUFFER.with_borrow(|data| {
        if let Ok(level) = Level::from_json(data) {
            APP.with_borrow_mut(|a| a.start(level));
            true
        } else {
            false
        }
    })
}
