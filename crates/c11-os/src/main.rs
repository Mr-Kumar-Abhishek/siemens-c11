#![no_std]
#![no_main]

use core::panic::PanicInfo;

use c11_arch::Arch;
use c11_drivers::buzzer::MonoBuzzer;
use c11_drivers::flash::NorFlashMmio;
use c11_drivers::gsm1800::{GsmBand, Gsm1800Modem};
use c11_drivers::keypad::KeypadMatrix;
use c11_drivers::lcd::AlphaLcdController;
use c11_drivers::pmu::PmuDriver;
use c11_drivers::serial::ServiceUart;
use c11_kernel::irq::KernelEvent;
use c11_os::C11Os;

static mut KERNEL_OS: C11Os = C11Os::new();

#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    let lcd = AlphaLcdController::new();
    let mut keypad = KeypadMatrix::new();
    let flash = NorFlashMmio::new();
    let mut modem = Gsm1800Modem::new();
    let uart = ServiceUart::new();
    let pmu = PmuDriver::new();

    unsafe {
        lcd.init();
        keypad.init();
        modem.init(GsmBand::Gsm1800);
        let _ = modem.read_sim_hardware();
    }

    let os = unsafe { &mut *core::ptr::addr_of_mut!(KERNEL_OS) };
    let _ = os.fs.load_from_flash(&flash);
    os.boot();

    unsafe {
        lcd.flush(&os.lcd);
    }

    loop {
        if let Some(ke) = unsafe { keypad.poll() } {
            let _ = os.events.push(KernelEvent::Key(ke));
        }

        if let Some(byte) = unsafe { uart.read_byte() } {
            if let Some(resp) = os.at.feed_byte(byte, &os.modem, &os.battery) {
                unsafe { uart.write_bytes(resp.as_bytes()) };
            }
        }

        unsafe {
            os.battery.charging = pmu.is_charging();
        }

        let _ = os.events.push(KernelEvent::Tick(10));
        while let Some(ev) = os.events.pop() {
            os.dispatch_event(ev);
        }

        os.render();
        unsafe {
            lcd.set_backlight(os.timer.backlight_on);
            lcd.flush(&os.lcd);
            MonoBuzzer::flush_to_hardware(&os.buzzer);
        }

        Arch::halt_wait_irq();
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    Arch::disable_irqs();
    loop {
        Arch::halt_wait_irq();
    }
}
