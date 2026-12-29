use c11_drivers::flash::{FlashError, NorFlash};
use c11_drivers::gsm1800::CallState;
use c11_drivers::keypad::KeyEvent;
use c11_kernel::{
    CapError, CapSet, IpcEndpoint, IrqRing, IrqSource, Message, Scheduler, SramBudget,
    TaskControlBlock,
};

use crate::ui::{C11Os, Screen};

pub const TASK_DISPLAY_UI: u8 = 1;
pub const TASK_TELEPHONY: u8 = 2;
pub const TASK_MESSAGING: u8 = 3;
pub const TASK_POWER_STORAGE: u8 = 4;

pub const OPCODE_INCOMING_CALL: u16 = 0x01;
pub const OPCODE_INCOMING_SMS: u16 = 0x02;

/// Isolated capability micro-kernel + user-space server system for the 1998 Siemens C11.
pub struct C11System {
    pub scheduler: Scheduler<8>,
    pub ipc_ui: IpcEndpoint<16>,
    pub ipc_telephony: IpcEndpoint<16>,
    pub irq_ring: IrqRing<16>,
    pub sram: SramBudget,
    pub os: C11Os,

    pub ui_caps: CapSet,
    pub telephony_caps: CapSet,
    pub messaging_caps: CapSet,
    pub power_storage_caps: CapSet,
}

impl Default for C11System {
    fn default() -> Self {
        Self::new()
    }
}

impl C11System {
    pub const fn new() -> Self {
        Self {
            scheduler: Scheduler::new(),
            ipc_ui: IpcEndpoint::new(),
            ipc_telephony: IpcEndpoint::new(),
            irq_ring: IrqRing::new(),
            sram: SramBudget::new(),
            os: C11Os::new(),

            ui_caps: CapSet::DISPLAY.union(CapSet::KEYPAD),
            telephony_caps: CapSet::MODEM.union(CapSet::BUZZER).union(CapSet::FS),
            messaging_caps: CapSet::MODEM.union(CapSet::FS),
            power_storage_caps: CapSet::PMU.union(CapSet::FLASH).union(CapSet::SERIAL).union(CapSet::FS),
        }
    }

    pub fn boot(&mut self) {
        let _ = self.sram.alloc(8 * 1024);
        let _ = self.scheduler.spawn(TaskControlBlock::new(
            TASK_TELEPHONY,
            "telephony_gsm1800",
            40,
            self.telephony_caps,
        ));
        let _ = self.scheduler.spawn(TaskControlBlock::new(
            TASK_DISPLAY_UI,
            "display_3x12",
            30,
            self.ui_caps,
        ));
        let _ = self.scheduler.spawn(TaskControlBlock::new(
            TASK_MESSAGING,
            "sms_multitap",
            25,
            self.messaging_caps,
        ));
        let _ = self.scheduler.spawn(TaskControlBlock::new(
            TASK_POWER_STORAGE,
            "pmu_c11fs",
            20,
            self.power_storage_caps,
        ));
        self.os.boot();
    }

    pub fn tick(&mut self, ms: u32) {
        while let Some(irq) = self.irq_ring.poll() {
            match irq {
                IrqSource::Modem => {
                    let _ = self.ipc_ui.send(Message::new(TASK_TELEPHONY, OPCODE_INCOMING_CALL, 0, 0));
                }
                IrqSource::ServiceUart => {
                    let _ = self.ipc_telephony.send(Message::new(TASK_POWER_STORAGE, OPCODE_INCOMING_SMS, 0, 0));
                }
                IrqSource::TimerTick | IrqSource::Keypad | IrqSource::Pmu => {}
            }
        }
        self.os.handle_tick(ms);
        self.os.render();
    }

    pub fn send_key_from_server(&mut self, caller: CapSet, ke: KeyEvent) -> Result<(), CapError> {
        caller.require(CapSet::KEYPAD)?;
        let _ = self.irq_ring.raise(IrqSource::Keypad);
        self.os.handle_key(ke);
        self.os.render();
        Ok(())
    }

    pub fn dial_from_server(&mut self, caller: CapSet, number: &[u8]) -> Result<bool, CapError> {
        caller.require(CapSet::MODEM)?;
        if self.os.modem.dial(number) {
            self.os.modem.answer();
            self.os.timer.reset_call_timer();
            self.os.fs.log_dialed(number, 0);
            self.os.screen = Screen::InCall;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn send_sms_from_server(&mut self, caller: CapSet, body: &[u8]) -> Result<bool, CapError> {
        caller.require(CapSet::MODEM.union(CapSet::FS))?;
        Ok(self.os.fs.store_sms(b"ME", body, false, true))
    }

    pub fn flush_flash_from_server(
        &mut self,
        caller: CapSet,
        flash: &mut impl NorFlash,
    ) -> Result<Result<(), FlashError>, CapError> {
        caller.require(CapSet::FLASH.union(CapSet::FS))?;
        Ok(self.os.fs.save_to_flash(flash))
    }

    pub fn trigger_incoming_call(&mut self, number: &[u8]) {
        let n = number.len().min(16);
        self.os.modem.active_number[..n].copy_from_slice(&number[..n]);
        self.os.modem.active_num_len = n as u8;
        self.os.modem.call_state = CallState::Ringing;
        self.os.timer.wake_backlight();
        self.os.buzzer.play_ringtone(self.os.fs.ringtone_idx);
        self.os.screen = Screen::IncomingCall;
        let _ = self.irq_ring.raise(IrqSource::Modem);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use c11_drivers::flash::RamFlash;
    use c11_drivers::keypad::Key;

    #[test]
    fn microkernel_boots_enforces_caps_and_ipc() {
        let mut sys = C11System::new();
        sys.boot();
        assert_eq!(sys.scheduler.count(), 4);
        assert_eq!(sys.scheduler.schedule_next().unwrap().id, TASK_TELEPHONY);

        // Least-privilege enforcement: UI cannot dial modem or write flash
        assert_eq!(sys.dial_from_server(sys.ui_caps, b"112"), Err(CapError::PermissionDenied));
        let mut flash = RamFlash::new();
        assert_eq!(
            sys.flush_flash_from_server(sys.messaging_caps, &mut flash),
            Err(CapError::PermissionDenied)
        );

        // Authorized servers succeed
        assert!(sys.send_key_from_server(sys.ui_caps, KeyEvent::press(Key::SoftLeft)).is_ok());
        assert_eq!(sys.dial_from_server(sys.telephony_caps, b"112"), Ok(true));
        assert!(sys.flush_flash_from_server(sys.power_storage_caps, &mut flash).is_ok());

        // Incoming call raises Modem IRQ and delivers IPC to UI server
        sys.trigger_incoming_call(b"999");
        sys.tick(10);
        let msg = sys.ipc_ui.recv().unwrap();
        assert_eq!(msg.opcode, OPCODE_INCOMING_CALL);
    }
}
