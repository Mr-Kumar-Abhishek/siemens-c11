/// 1 kHz monotonic system timer for Siemens C11.
/// Per GSMArena spec: NO wall-clock RTC and NO alarm clock.
#[derive(Debug, Clone, Copy)]
pub struct SysTimer {
    pub uptime_ms: u64,
    pub backlight_on: bool,
    pub backlight_idle_ms: u32,
    pub backlight_timeout_ms: u32,
    pub call_duration_ms: u32,
    pub sec_accum_ms: u32,
}

impl SysTimer {
    pub const fn new() -> Self {
        Self {
            uptime_ms: 0,
            backlight_on: true,
            backlight_idle_ms: 0,
            backlight_timeout_ms: 15_000,
            call_duration_ms: 0,
            sec_accum_ms: 0,
        }
    }

    pub fn wake_backlight(&mut self) {
        self.backlight_on = true;
        self.backlight_idle_ms = 0;
    }

    pub fn reset_call_timer(&mut self) {
        self.call_duration_ms = 0;
    }

    pub fn call_duration_secs(&self) -> u16 {
        (self.call_duration_ms / 1000) as u16
    }

    /// Advance timer by `ms` milliseconds. Returns whole elapsed seconds since last call.
    pub fn tick(&mut self, ms: u32, in_call: bool) -> u32 {
        self.uptime_ms = self.uptime_ms.saturating_add(ms as u64);
        if self.backlight_on {
            self.backlight_idle_ms = self.backlight_idle_ms.saturating_add(ms);
            if self.backlight_idle_ms >= self.backlight_timeout_ms {
                self.backlight_on = false;
            }
        }
        if in_call {
            self.call_duration_ms = self.call_duration_ms.saturating_add(ms);
        }
        self.sec_accum_ms = self.sec_accum_ms.saturating_add(ms);
        let secs = self.sec_accum_ms / 1000;
        self.sec_accum_ms %= 1000;
        secs
    }
}

impl Default for SysTimer {
    fn default() -> Self {
        Self::new()
    }
}
