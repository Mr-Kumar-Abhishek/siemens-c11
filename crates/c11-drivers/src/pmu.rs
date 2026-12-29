use c11_arch::mmio::ReadOnly;

const PMU_STATUS_REG: usize = 0x5000_5000;

/// Siemens C11 removable Ni-MH 700 mAh battery specifications.
pub const NIMH_CAPACITY_MAH: u16 = 700;
pub const STANDBY_HOURS: u16 = 80;
pub const TALK_MINUTES: u16 = 300; // 5 hours

const STANDBY_SECS_FULL: u32 = (STANDBY_HOURS as u32) * 3600; // 288,000 s
const TALK_SECS_FULL: u32 = (TALK_MINUTES as u32) * 60; // 18,000 s

#[derive(Debug, Clone, Copy)]
pub struct BatteryState {
    /// Remaining charge in fixed-point hundredths of a percent (`10_000` = 100.00%).
    pub charge_bp: u32,
    pub charging: bool,
    pub standby_secs: u32,
    pub talk_secs: u32,
}

impl BatteryState {
    pub const fn new() -> Self {
        Self {
            charge_bp: 10_000,
            charging: false,
            standby_secs: 0,
            talk_secs: 0,
        }
    }

    pub fn tick_secs(&mut self, secs: u32, in_call: bool) {
        if self.charging {
            let gain = secs.saturating_mul(20);
            self.charge_bp = (self.charge_bp + gain).min(10_000);
            return;
        }
        if in_call {
            self.talk_secs = self.talk_secs.saturating_add(secs);
            // 10_000 bp / 18_000 s = 5/9 bp per second
            let drain = (secs.saturating_mul(10_000)) / TALK_SECS_FULL;
            self.charge_bp = self.charge_bp.saturating_sub(drain.max(1));
        } else {
            self.standby_secs = self.standby_secs.saturating_add(secs);
            // 10_000 bp / 288_000 s
            let drain = (secs.saturating_mul(10_000)) / STANDBY_SECS_FULL;
            if drain > 0 {
                self.charge_bp = self.charge_bp.saturating_sub(drain);
            }
        }
    }

    pub fn level_pct(&self) -> u8 {
        ((self.charge_bp / 100).min(100)) as u8
    }

    /// 3-cell Ni-MH voltage curve (`3000..=3950 mV`).
    pub fn millivolts(&self) -> u16 {
        3000 + ((self.charge_bp * 950) / 10_000) as u16
    }

    pub fn bars(&self) -> u8 {
        match self.level_pct() {
            0..=9 => 0,
            10..=29 => 1,
            30..=54 => 2,
            55..=79 => 3,
            _ => 4,
        }
    }

    pub fn is_low(&self) -> bool {
        self.level_pct() <= 10 && !self.charging
    }
}

impl Default for BatteryState {
    fn default() -> Self {
        Self::new()
    }
}

pub struct PmuDriver;

impl PmuDriver {
    pub const fn new() -> Self {
        Self
    }

    pub unsafe fn is_charging(&self) -> bool {
        (unsafe { ReadOnly::<u32>::new(PMU_STATUS_REG).read() } & 0x1) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nimh_700mah_standby_and_talk_discharge() {
        let mut bat = BatteryState::new();
        assert_eq!(bat.level_pct(), 100);
        assert_eq!(bat.bars(), 4);

        // 40 hours standby -> ~50% remaining
        bat.tick_secs(40 * 3600, false);
        assert!((49..=51).contains(&bat.level_pct()));

        // 2.5 hours talk -> ~0% remaining
        bat.tick_secs(150 * 60, true);
        assert!(bat.is_low());
    }
}
