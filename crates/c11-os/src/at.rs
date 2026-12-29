use c11_drivers::gsm1800::Gsm1800Modem;
use c11_drivers::pmu::BatteryState;

/// Service-port AT command parser for factory diagnostics.
pub struct AtParser {
    line: [u8; 64],
    len: usize,
}

impl AtParser {
    pub const fn new() -> Self {
        Self {
            line: [0; 64],
            len: 0,
        }
    }

    pub fn feed_byte(
        &mut self,
        b: u8,
        modem: &Gsm1800Modem,
        battery: &BatteryState,
    ) -> Option<&'static str> {
        if b == b'\r' || b == b'\n' {
            if self.len == 0 {
                return None;
            }
            let cmd = core::str::from_utf8(&self.line[..self.len]).unwrap_or("");
            let resp = Self::eval(cmd, modem, battery);
            self.len = 0;
            return Some(resp);
        }
        if self.len < self.line.len() {
            self.line[self.len] = b;
            self.len += 1;
        }
        None
    }

    pub fn eval(cmd: &str, modem: &Gsm1800Modem, battery: &BatteryState) -> &'static str {
        if cmd.eq_ignore_ascii_case("AT") {
            "OK\r\n"
        } else if cmd.eq_ignore_ascii_case("ATI") {
            "Siemens C11 Rust OS\r\nOK\r\n"
        } else if cmd.eq_ignore_ascii_case("AT+CGMM") {
            "SIEMENS C11\r\nOK\r\n"
        } else if cmd.eq_ignore_ascii_case("AT+CPBR=?") {
            "+CPBR: (1-50),16,12\r\nOK\r\n"
        } else if cmd.eq_ignore_ascii_case("AT+CSQ") {
            if modem.rssi >= 20 {
                "+CSQ: 24,0\r\nOK\r\n"
            } else {
                "+CSQ: 10,0\r\nOK\r\n"
            }
        } else if cmd.eq_ignore_ascii_case("AT+CBC") {
            if battery.is_low() {
                "+CBC: 0,10\r\nOK\r\n"
            } else {
                "+CBC: 0,100\r\nOK\r\n"
            }
        } else if cmd.eq_ignore_ascii_case("ATH") {
            "OK\r\n"
        } else {
            "ERROR\r\n"
        }
    }
}

impl Default for AtParser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_commands_return_siemens_c11_identity() {
        let mut at = AtParser::new();
        let modem = Gsm1800Modem::new();
        let bat = BatteryState::new();
        let mut last = None;
        for &b in b"AT+CGMM\r" {
            last = at.feed_byte(b, &modem, &bat);
        }
        assert_eq!(last, Some("SIEMENS C11\r\nOK\r\n"));
        assert_eq!(AtParser::eval("AT+CPBR=?", &modem, &bat), "+CPBR: (1-50),16,12\r\nOK\r\n");
    }
}
