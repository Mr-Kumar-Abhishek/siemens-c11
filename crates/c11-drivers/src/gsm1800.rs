use c11_arch::mmio::{ReadOnly, WriteOnly};

const GSM_BASE: usize = 0x5000_3000;
const GSM_BAND_REG: usize = GSM_BASE;
const SIM_STATUS_REG: usize = GSM_BASE + 0x04;

pub const DCS1800_ARFCN_MIN: u16 = 512;
pub const DCS1800_ARFCN_MAX: u16 = 885;
pub const DCS1800_TX_POWER_MW: u16 = 1000;

/// Siemens C11 supports single-band 2G GSM 1800 (DCS 1800 MHz) only (no GSM 900, no GPRS, no EDGE).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GsmBand {
    Gsm1800,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimState {
    Absent,
    Ready,
    PinLocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallState {
    Idle,
    Dialing,
    Ringing,
    Active,
}

#[derive(Debug, Clone, Copy)]
pub struct Gsm1800Modem {
    pub band: GsmBand,
    pub arfcn: u16,
    pub tx_power_mw: u16,
    pub sim: SimState,
    pub registered: bool,
    pub rssi: u8,
    pub operator: [u8; 12],
    pub operator_len: u8,
    pub call_state: CallState,
    pub active_number: [u8; 16],
    pub active_num_len: u8,
}

impl Gsm1800Modem {
    pub const fn new() -> Self {
        Self {
            band: GsmBand::Gsm1800,
            arfcn: 620,
            tx_power_mw: DCS1800_TX_POWER_MW,
            sim: SimState::Ready,
            registered: true,
            rssi: 24,
            operator: *b"SIEMENS 1800",
            operator_len: 12,
            call_state: CallState::Idle,
            active_number: [0; 16],
            active_num_len: 0,
        }
    }

    pub unsafe fn init(&mut self, band: GsmBand) {
        self.band = band;
        let reg = WriteOnly::<u32>::new(GSM_BAND_REG);
        unsafe {
            reg.write(1800);
        }
    }

    pub fn set_arfcn(&mut self, arfcn: u16) -> bool {
        if (DCS1800_ARFCN_MIN..=DCS1800_ARFCN_MAX).contains(&arfcn) {
            self.arfcn = arfcn;
            true
        } else {
            false
        }
    }

    pub unsafe fn read_sim_hardware(&mut self) -> SimState {
        let raw = unsafe { ReadOnly::<u32>::new(SIM_STATUS_REG).read() };
        self.sim = match raw & 0x3 {
            0 => SimState::Ready,
            1 => SimState::PinLocked,
            _ => SimState::Absent,
        };
        self.sim
    }

    pub fn signal_bars(&self) -> u8 {
        if !self.registered || self.sim != SimState::Ready {
            return 0;
        }
        match self.rssi {
            0..=5 => 1,
            6..=13 => 2,
            14..=21 => 3,
            _ => 4,
        }
    }

    pub fn operator_str(&self) -> &str {
        core::str::from_utf8(&self.operator[..self.operator_len as usize]).unwrap_or("GSM 1800")
    }

    pub fn dial(&mut self, number: &[u8]) -> bool {
        if self.sim != SimState::Ready || !self.registered || number.is_empty() {
            return false;
        }
        let n = number.len().min(16);
        self.active_number[..n].copy_from_slice(&number[..n]);
        self.active_num_len = n as u8;
        self.call_state = CallState::Dialing;
        true
    }

    pub fn answer(&mut self) -> bool {
        if self.call_state == CallState::Ringing || self.call_state == CallState::Dialing {
            self.call_state = CallState::Active;
            true
        } else {
            false
        }
    }

    pub fn hangup(&mut self) {
        self.call_state = CallState::Idle;
        self.active_num_len = 0;
    }

    pub fn active_number_str(&self) -> &str {
        core::str::from_utf8(&self.active_number[..self.active_num_len as usize]).unwrap_or("")
    }
}

impl Default for Gsm1800Modem {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gsm1800_dcs_band_arfcn_and_call() {
        let mut modem = Gsm1800Modem::new();
        assert_eq!(modem.band, GsmBand::Gsm1800);
        assert_eq!(modem.tx_power_mw, 1000);
        assert!(modem.set_arfcn(512));
        assert!(modem.set_arfcn(885));
        assert!(!modem.set_arfcn(124)); // GSM 900 ARFCN rejected
        assert_eq!(modem.signal_bars(), 4);
        assert!(modem.dial(b"112"));
        assert_eq!(modem.call_state, CallState::Dialing);
        assert!(modem.answer());
        assert_eq!(modem.call_state, CallState::Active);
        assert_eq!(modem.active_number_str(), "112");
        modem.hangup();
        assert_eq!(modem.call_state, CallState::Idle);
    }
}
