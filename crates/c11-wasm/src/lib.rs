//! `#![cfg_attr(target_arch = "wasm32", no_std)]` WebAssembly C-ABI bindings for the Siemens C11 Rust OS.

#![cfg_attr(target_arch = "wasm32", no_std)]

use core::cell::UnsafeCell;

use c11_drivers::keypad::{Key, KeyEvent};
use c11_drivers::lcd::LCD_BYTES;
use c11_os::C11Os;

struct OsCell(UnsafeCell<Option<C11Os>>);

// SAFETY: WebAssembly execution in this module is single-threaded.
unsafe impl Sync for OsCell {}

static OS: OsCell = OsCell(UnsafeCell::new(None));

#[cfg(target_arch = "wasm32")]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

fn with_os<R>(f: impl FnOnce(&mut C11Os) -> R) -> Option<R> {
    // SAFETY: Single-threaded WASM / synchronized test access.
    let slot = unsafe { &mut *OS.0.get() };
    slot.as_mut().map(f)
}

/// Boots the Siemens C11 OS and renders the initial 3×12 alphanumeric LCD frame.
#[no_mangle]
pub extern "C" fn c11_init() {
    let mut os = C11Os::new();
    os.boot();
    // SAFETY: Single-threaded WASM initialization.
    unsafe {
        *OS.0.get() = Some(os);
    }
}

/// Advances the OS monotonic timer by 1 second and re-renders.
#[no_mangle]
pub extern "C" fn c11_tick() {
    let _ = with_os(|os| {
        os.handle_tick(1000);
        os.render();
    });
}

/// Dispatches a keypad event (`code: 0..=17`, `long_press != 0` for long press) and re-renders.
#[no_mangle]
pub extern "C" fn c11_key(code: u32, long_press: u32) {
    if let Some(key) = Key::from_code(code) {
        let ev = if long_press != 0 {
            KeyEvent::long_press(key)
        } else {
            KeyEvent::press(key)
        };
        let _ = with_os(|os| {
            os.handle_key(ev);
            os.render();
        });
    }
}

/// Returns a pointer to the 36-byte 3×12 ASCII LCD buffer.
#[no_mangle]
pub extern "C" fn c11_lcd_ptr() -> *const u8 {
    with_os(|os| os.lcd.as_bytes().as_ptr()).unwrap_or(core::ptr::null())
}

/// Returns the LCD buffer length in bytes (`36`).
#[no_mangle]
pub extern "C" fn c11_lcd_len() -> usize {
    LCD_BYTES
}

/// Returns packed status icons bitmask (`StatusIcons::pack_u32()`).
#[no_mangle]
pub extern "C" fn c11_icons() -> u32 {
    with_os(|os| os.lcd.icons.pack_u32()).unwrap_or(0)
}

/// Returns `1` if the green LCD backlight is on, `0` otherwise.
#[no_mangle]
pub extern "C" fn c11_backlight() -> u32 {
    with_os(|os| u32::from(os.lcd.backlight)).unwrap_or(1)
}

/// Returns the active casing color (`0` = Blue, `1` = Red, `2` = Grey).
#[no_mangle]
pub extern "C" fn c11_color() -> u32 {
    with_os(|os| os.fs.casing_color as u32).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wasm_ffi_boots_and_renders_3x12() {
        c11_init();
        assert_eq!(c11_lcd_len(), 36);
        let ptr = c11_lcd_ptr();
        assert!(!ptr.is_null());
        c11_tick();
        c11_key(12, 0); // SoftLeft -> Main Menu
        // SAFETY: ptr points to static 36-byte LCD buffer inside OS.
        let bytes = unsafe { core::slice::from_raw_parts(ptr, c11_lcd_len()) };
        assert_eq!(&bytes[0..4], b"Menu");
    }
}
