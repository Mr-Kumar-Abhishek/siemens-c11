use c11_arch::mmio::WriteOnly;

const BUZZER_FREQ_REG: usize = 0x5000_4000;
const BUZZER_CTRL_REG: usize = 0x5000_4004;

pub const RINGTONE_COUNT: usize = 5;

pub const RINGTONE_NAMES: [&str; RINGTONE_COUNT] = [
    "Siemens 1",
    "Classic",
    "Chime",
    "Alpine",
    "Pulse",
];

/// Monophonic piezo buzzer for Siemens C11 (no loudspeaker, no vibration motor, no composer).
#[derive(Debug, Clone, Copy)]
pub struct MonoBuzzer {
    pub ringtone_idx: u8,
    pub silent: bool,
    pub playing: bool,
    pub current_hz: u16,
}

impl MonoBuzzer {
    pub const fn new() -> Self {
        Self {
            ringtone_idx: 0,
            silent: false,
            playing: false,
            current_hz: 0,
        }
    }

    pub fn play_ringtone(&mut self, idx: u8) {
        self.ringtone_idx = idx % (RINGTONE_COUNT as u8);
        if self.silent {
            self.stop();
            return;
        }
        self.playing = true;
        self.current_hz = match self.ringtone_idx {
            0 => 880,
            1 => 1046,
            2 => 1174,
            3 => 1318,
            _ => 987,
        };
    }

    pub fn beep_key(&mut self) {
        if !self.silent {
            self.current_hz = 2000;
        }
    }

    pub fn stop(&mut self) {
        self.playing = false;
        self.current_hz = 0;
    }

    pub unsafe fn flush_to_hardware(buzzer: &Self) {
        let freq = WriteOnly::<u32>::new(BUZZER_FREQ_REG);
        let ctrl = WriteOnly::<u32>::new(BUZZER_CTRL_REG);
        unsafe {
            freq.write(buzzer.current_hz as u32);
            ctrl.write(if buzzer.playing && !buzzer.silent { 1 } else { 0 });
        }
    }
}

impl Default for MonoBuzzer {
    fn default() -> Self {
        Self::new()
    }
}
