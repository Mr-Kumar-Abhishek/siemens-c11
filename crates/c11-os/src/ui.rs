use c11_drivers::buzzer::{MonoBuzzer, RINGTONE_COUNT, RINGTONE_NAMES};
use c11_drivers::gsm1800::{CallState, Gsm1800Modem};
use c11_drivers::keypad::{Key, KeyEvent};
use c11_drivers::lcd::AlphaLcd;
use c11_drivers::pmu::BatteryState;
use c11_kernel::c11fs::{C11Fs, CasingColor, MAX_CONTACTS, MAX_DIALED, MAX_MISSED, MAX_RECEIVED, MAX_SMS};
use c11_kernel::irq::{EventQueue, KernelEvent};
use c11_kernel::timer::SysTimer;

use crate::at::AtParser;
use crate::lang::{get_lang, LANGUAGES, LANG_COUNT};
use crate::multitap::MultiTap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallLogKind {
    Dialed,
    Received,
    Missed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Standby,
    Dialing,
    IncomingCall,
    InCall,
    MainMenu,
    Phonebook,
    SmsMenu,
    SmsInbox,
    SmsCompose,
    SmsSentNotice,
    CallLogMenu,
    CallLogView(CallLogKind),
    SettingsMenu,
    LanguageSelect,
    RingtoneSelect,
    ColorSelect,
    DeviceInfo,
}

/// Top-level Siemens C11 OS state machine.
pub struct C11Os {
    pub lcd: AlphaLcd,
    pub modem: Gsm1800Modem,
    pub buzzer: MonoBuzzer,
    pub battery: BatteryState,
    pub events: EventQueue<32>,
    pub timer: SysTimer,
    pub fs: C11Fs,
    pub at: AtParser,
    pub multitap: MultiTap,
    pub screen: Screen,
    pub locked: bool,
    pub menu_idx: usize,
    pub sub_idx: usize,
    pub dial_buf: [u8; 16],
    pub dial_len: usize,
    pub notice_ticks: u8,
}

impl C11Os {
    pub const fn new() -> Self {
        Self {
            lcd: AlphaLcd::new(),
            modem: Gsm1800Modem::new(),
            buzzer: MonoBuzzer::new(),
            battery: BatteryState::new(),
            events: EventQueue::new(),
            timer: SysTimer::new(),
            fs: C11Fs::new(),
            at: AtParser::new(),
            multitap: MultiTap::new(),
            screen: Screen::Standby,
            locked: false,
            menu_idx: 0,
            sub_idx: 0,
            dial_buf: [0; 16],
            dial_len: 0,
            notice_ticks: 0,
        }
    }

    pub fn boot(&mut self) {
        if self.fs.contact_count() == 0 {
            self.fs.seed_defaults();
        }
        self.buzzer.ringtone_idx = self.fs.ringtone_idx;
        self.buzzer.silent = self.fs.silent;
        self.render();
    }

    pub fn dispatch_event(&mut self, ev: KernelEvent) {
        match ev {
            KernelEvent::Key(ke) => self.handle_key(ke),
            KernelEvent::Tick(ms) => self.handle_tick(ms),
            KernelEvent::IncomingCall(num, len) => {
                let n = (len as usize).min(16);
                self.modem.active_number[..n].copy_from_slice(&num[..n]);
                self.modem.active_num_len = n as u8;
                self.modem.call_state = CallState::Ringing;
                self.timer.wake_backlight();
                self.buzzer.play_ringtone(self.fs.ringtone_idx);
                self.screen = Screen::IncomingCall;
            }
            KernelEvent::IncomingSms => {
                let _ = self.fs.store_sms(b"NETWORK", b"GSM 1800 Msg", true, false);
                self.timer.wake_backlight();
            }
            KernelEvent::BatteryLow => {
                self.buzzer.beep_key();
            }
        }
    }

    pub fn handle_tick(&mut self, ms: u32) {
        self.multitap.tick(ms);
        let in_call = self.modem.call_state == CallState::Active;
        let secs = self.timer.tick(ms, in_call);
        if secs > 0 {
            self.battery.tick_secs(secs, in_call);
            if self.screen == Screen::SmsSentNotice {
                self.notice_ticks = self.notice_ticks.saturating_add(1);
                if self.notice_ticks >= 2 {
                    self.notice_ticks = 0;
                    self.screen = Screen::SmsMenu;
                }
            }
        }
    }

    pub fn handle_key(&mut self, ke: KeyEvent) {
        self.timer.wake_backlight();
        self.buzzer.beep_key();

        if self.locked {
            if ke.key == Key::Hash && ke.long_press {
                self.locked = false;
            }
            return;
        }

        // Long-press '#' on Standby locks keypad (classic Siemens behavior)
        if self.screen == Screen::Standby && ke.key == Key::Hash && ke.long_press {
            self.locked = true;
            return;
        }

        match self.screen {
            Screen::Standby => self.on_standby_key(ke.key),
            Screen::Dialing => self.on_dialing_key(ke.key),
            Screen::IncomingCall => self.on_incoming_key(ke.key),
            Screen::InCall => {
                if ke.key == Key::End || ke.key == Key::SoftRight {
                    self.end_active_call();
                }
            }
            Screen::MainMenu => self.on_main_menu_key(ke.key),
            Screen::Phonebook => self.on_phonebook_key(ke.key),
            Screen::SmsMenu => self.on_sms_menu_key(ke.key),
            Screen::SmsInbox => self.on_sms_inbox_key(ke.key),
            Screen::SmsCompose => self.on_sms_compose_key(ke.key),
            Screen::SmsSentNotice => {
                self.screen = Screen::SmsMenu;
            }
            Screen::CallLogMenu => self.on_call_log_menu_key(ke.key),
            Screen::CallLogView(kind) => self.on_call_log_view_key(ke.key, kind),
            Screen::SettingsMenu => self.on_settings_menu_key(ke.key),
            Screen::LanguageSelect => self.on_language_key(ke.key),
            Screen::RingtoneSelect => self.on_ringtone_key(ke.key),
            Screen::ColorSelect => self.on_color_key(ke.key),
            Screen::DeviceInfo => {
                if ke.key == Key::SoftRight || ke.key == Key::End {
                    self.screen = Screen::SettingsMenu;
                }
            }
        }
    }

    fn on_standby_key(&mut self, key: Key) {
        if let Some(ch) = key.digit_char() {
            self.dial_buf[0] = ch;
            self.dial_len = 1;
            self.screen = Screen::Dialing;
            return;
        }
        match key {
            Key::SoftLeft => {
                self.menu_idx = 0;
                self.screen = Screen::MainMenu;
            }
            Key::SoftRight | Key::Down | Key::Up => {
                self.sub_idx = 0;
                self.screen = Screen::Phonebook;
            }
            Key::Call => {
                self.sub_idx = 0;
                self.screen = Screen::CallLogView(CallLogKind::Dialed);
            }
            _ => {}
        }
    }

    fn on_dialing_key(&mut self, key: Key) {
        if let Some(ch) = key.digit_char() {
            if self.dial_len < self.dial_buf.len() {
                self.dial_buf[self.dial_len] = ch;
                self.dial_len += 1;
            }
            return;
        }
        match key {
            Key::Call | Key::SoftLeft => {
                if self.dial_len > 0 {
                    let num = &self.dial_buf[..self.dial_len];
                    if self.modem.dial(num) {
                        self.modem.answer();
                        self.timer.reset_call_timer();
                        self.fs.log_dialed(num, 0);
                        self.screen = Screen::InCall;
                    }
                }
            }
            Key::SoftRight => {
                if self.dial_len > 0 {
                    self.dial_len -= 1;
                }
                if self.dial_len == 0 {
                    self.screen = Screen::Standby;
                }
            }
            Key::End => {
                self.dial_len = 0;
                self.screen = Screen::Standby;
            }
            _ => {}
        }
    }

    fn on_incoming_key(&mut self, key: Key) {
        match key {
            Key::Call | Key::SoftLeft => {
                self.buzzer.stop();
                self.modem.answer();
                self.timer.reset_call_timer();
                let mut num = [0u8; 16];
                let n = self.modem.active_num_len as usize;
                num[..n].copy_from_slice(&self.modem.active_number[..n]);
                self.fs.log_received(&num[..n], 0);
                self.screen = Screen::InCall;
            }
            Key::End | Key::SoftRight => {
                self.buzzer.stop();
                let mut num = [0u8; 16];
                let n = self.modem.active_num_len as usize;
                num[..n].copy_from_slice(&self.modem.active_number[..n]);
                self.fs.log_missed(&num[..n]);
                self.modem.hangup();
                self.screen = Screen::Standby;
            }
            _ => {}
        }
    }

    fn end_active_call(&mut self) {
        self.modem.hangup();
        self.buzzer.stop();
        self.dial_len = 0;
        self.screen = Screen::Standby;
    }

    fn on_main_menu_key(&mut self, key: Key) {
        match key {
            Key::Up => self.menu_idx = (self.menu_idx + 3) % 4,
            Key::Down => self.menu_idx = (self.menu_idx + 1) % 4,
            Key::SoftLeft => {
                self.sub_idx = 0;
                self.screen = match self.menu_idx {
                    0 => Screen::Phonebook,
                    1 => Screen::SmsMenu,
                    2 => Screen::CallLogMenu,
                    _ => Screen::SettingsMenu,
                };
            }
            Key::SoftRight | Key::End => self.screen = Screen::Standby,
            _ => {}
        }
    }

    fn on_phonebook_key(&mut self, key: Key) {
        let count = self.fs.contact_count();
        match key {
            Key::Up if count > 0 => self.sub_idx = (self.sub_idx + MAX_CONTACTS - 1) % MAX_CONTACTS,
            Key::Down if count > 0 => self.sub_idx = (self.sub_idx + 1) % MAX_CONTACTS,
            Key::Call | Key::SoftLeft => {
                if let Some(c) = self.nth_used_contact(self.sub_idx) {
                    let mut num = [0u8; 16];
                    let nl = c.num_len as usize;
                    num[..nl].copy_from_slice(&c.number[..nl]);
                    if self.modem.dial(&num[..nl]) {
                        self.modem.answer();
                        self.timer.reset_call_timer();
                        self.fs.log_dialed(&num[..nl], 0);
                        self.screen = Screen::InCall;
                    }
                }
            }
            Key::SoftRight => self.screen = Screen::MainMenu,
            Key::End => self.screen = Screen::Standby,
            _ => {}
        }
    }

    fn on_sms_menu_key(&mut self, key: Key) {
        match key {
            Key::Up => self.sub_idx = (self.sub_idx + 1) % 2,
            Key::Down => self.sub_idx = (self.sub_idx + 1) % 2,
            Key::SoftLeft => {
                if self.sub_idx == 0 {
                    self.sub_idx = 0;
                    self.screen = Screen::SmsInbox;
                } else {
                    self.multitap.clear();
                    self.screen = Screen::SmsCompose;
                }
            }
            Key::SoftRight => self.screen = Screen::MainMenu,
            Key::End => self.screen = Screen::Standby,
            _ => {}
        }
    }

    fn on_sms_inbox_key(&mut self, key: Key) {
        let count = self.fs.sms_count();
        match key {
            Key::Up if count > 0 => self.sub_idx = (self.sub_idx + count - 1) % count,
            Key::Down if count > 0 => self.sub_idx = (self.sub_idx + 1) % count,
            Key::SoftLeft => {
                if let Some(idx) = self.nth_used_sms_index(self.sub_idx) {
                    self.fs.sms[idx].unread = false;
                }
            }
            Key::SoftRight => {
                self.sub_idx = 0;
                self.screen = Screen::SmsMenu;
            }
            Key::End => self.screen = Screen::Standby,
            _ => {}
        }
    }

    fn on_sms_compose_key(&mut self, key: Key) {
        match key {
            Key::SoftLeft => {
                if self.multitap.len > 0 {
                    let mut body = [0u8; 64];
                    let n = self.multitap.len.min(64);
                    body[..n].copy_from_slice(&self.multitap.buf[..n]);
                    let _ = self.fs.store_sms(b"ME", &body[..n], false, true);
                    self.multitap.clear();
                    self.notice_ticks = 0;
                    self.screen = Screen::SmsSentNotice;
                }
            }
            Key::SoftRight => {
                self.sub_idx = 1;
                self.screen = Screen::SmsMenu;
            }
            Key::End => self.screen = Screen::Standby,
            _ => self.multitap.press(key),
        }
    }

    fn on_call_log_menu_key(&mut self, key: Key) {
        match key {
            Key::Up => self.sub_idx = (self.sub_idx + 2) % 3,
            Key::Down => self.sub_idx = (self.sub_idx + 1) % 3,
            Key::SoftLeft => {
                let kind = match self.sub_idx {
                    0 => CallLogKind::Dialed,
                    1 => CallLogKind::Received,
                    _ => CallLogKind::Missed,
                };
                self.sub_idx = 0;
                self.screen = Screen::CallLogView(kind);
            }
            Key::SoftRight => self.screen = Screen::MainMenu,
            Key::End => self.screen = Screen::Standby,
            _ => {}
        }
    }

    fn on_call_log_view_key(&mut self, key: Key, kind: CallLogKind) {
        let cap = match kind {
            CallLogKind::Dialed => MAX_DIALED,
            CallLogKind::Received => MAX_RECEIVED,
            CallLogKind::Missed => MAX_MISSED,
        };
        match key {
            Key::Up => self.sub_idx = (self.sub_idx + cap - 1) % cap,
            Key::Down => self.sub_idx = (self.sub_idx + 1) % cap,
            Key::SoftRight => {
                self.sub_idx = 0;
                self.screen = Screen::CallLogMenu;
            }
            Key::End => self.screen = Screen::Standby,
            _ => {}
        }
    }

    fn on_settings_menu_key(&mut self, key: Key) {
        match key {
            Key::Up => self.sub_idx = (self.sub_idx + 4) % 5,
            Key::Down => self.sub_idx = (self.sub_idx + 1) % 5,
            Key::SoftLeft => match self.sub_idx {
                0 => {
                    self.sub_idx = self.fs.language_idx as usize;
                    self.screen = Screen::LanguageSelect;
                }
                1 => {
                    self.sub_idx = self.fs.ringtone_idx as usize;
                    self.screen = Screen::RingtoneSelect;
                }
                2 => {
                    self.fs.silent = !self.fs.silent;
                    self.buzzer.silent = self.fs.silent;
                }
                3 => {
                    self.sub_idx = self.fs.casing_color as usize;
                    self.screen = Screen::ColorSelect;
                }
                _ => self.screen = Screen::DeviceInfo,
            },
            Key::SoftRight => self.screen = Screen::MainMenu,
            Key::End => self.screen = Screen::Standby,
            _ => {}
        }
    }

    fn on_language_key(&mut self, key: Key) {
        match key {
            Key::Up => self.sub_idx = (self.sub_idx + LANG_COUNT - 1) % LANG_COUNT,
            Key::Down => self.sub_idx = (self.sub_idx + 1) % LANG_COUNT,
            Key::SoftLeft => {
                self.fs.set_language(self.sub_idx as u8);
                self.sub_idx = 0;
                self.screen = Screen::SettingsMenu;
            }
            Key::SoftRight => {
                self.sub_idx = 0;
                self.screen = Screen::SettingsMenu;
            }
            Key::End => self.screen = Screen::Standby,
            _ => {}
        }
    }

    fn on_ringtone_key(&mut self, key: Key) {
        match key {
            Key::Up => self.sub_idx = (self.sub_idx + RINGTONE_COUNT - 1) % RINGTONE_COUNT,
            Key::Down => self.sub_idx = (self.sub_idx + 1) % RINGTONE_COUNT,
            Key::SoftLeft => {
                self.fs.ringtone_idx = self.sub_idx as u8;
                self.buzzer.play_ringtone(self.fs.ringtone_idx);
                self.sub_idx = 1;
                self.screen = Screen::SettingsMenu;
            }
            Key::SoftRight => {
                self.buzzer.stop();
                self.sub_idx = 1;
                self.screen = Screen::SettingsMenu;
            }
            Key::End => {
                self.buzzer.stop();
                self.screen = Screen::Standby;
            }
            _ => {}
        }
    }

    fn on_color_key(&mut self, key: Key) {
        match key {
            Key::Up => self.sub_idx = (self.sub_idx + 2) % 3,
            Key::Down => self.sub_idx = (self.sub_idx + 1) % 3,
            Key::SoftLeft => {
                self.fs.casing_color = CasingColor::from_u8(self.sub_idx as u8);
                self.sub_idx = 3;
                self.screen = Screen::SettingsMenu;
            }
            Key::SoftRight => {
                self.sub_idx = 3;
                self.screen = Screen::SettingsMenu;
            }
            Key::End => self.screen = Screen::Standby,
            _ => {}
        }
    }

    fn nth_used_contact(&self, n: usize) -> Option<&c11_kernel::c11fs::Contact> {
        let count = self.fs.contact_count();
        if count == 0 {
            return None;
        }
        let target = n % count;
        let mut seen = 0;
        let mut i = 0;
        while i < MAX_CONTACTS {
            if self.fs.contacts[i].used {
                if seen == target {
                    return Some(&self.fs.contacts[i]);
                }
                seen += 1;
            }
            i += 1;
        }
        None
    }

    fn nth_used_sms_index(&self, n: usize) -> Option<usize> {
        let count = self.fs.sms_count();
        if count == 0 {
            return None;
        }
        let target = n % count;
        let mut seen = 0;
        let mut i = 0;
        while i < MAX_SMS {
            if self.fs.sms[i].used {
                if seen == target {
                    return Some(i);
                }
                seen += 1;
            }
            i += 1;
        }
        None
    }

    /// Render current OS state to the 3×12 alphanumeric monochrome LCD.
    pub fn render(&mut self) {
        let lang = get_lang(self.fs.language_idx);
        self.lcd.clear();
        self.lcd.backlight = self.timer.backlight_on;
        self.lcd.icons.signal_bars = self.modem.signal_bars();
        self.lcd.icons.battery_bars = self.battery.bars();
        self.lcd.icons.sms_unread = self.fs.unread_sms_count() > 0;
        self.lcd.icons.key_locked = self.locked;
        self.lcd.icons.silent = self.fs.silent;
        self.lcd.icons.in_call = self.modem.call_state == CallState::Active;

        if self.locked {
            self.lcd.write_line(0, self.modem.operator_str());
            self.lcd.write_line(1, lang.locked);
            self.lcd.write_line(2, "Hold #");
            return;
        }

        match self.screen {
            Screen::Standby => {
                // GSMArena spec: NO clock / alarm on Siemens C11
                self.lcd.write_line(0, self.modem.operator_str());
                self.lcd.write_line(1, "C11 GSM1800");
                self.lcd.write_softkeys(lang.menu, lang.names);
            }
            Screen::Dialing => {
                self.lcd.write_line(0, lang.calling);
                let num = core::str::from_utf8(&self.dial_buf[..self.dial_len]).unwrap_or("");
                self.lcd.write_line(1, num);
                self.lcd.write_softkeys("Call", "Clear");
            }
            Screen::IncomingCall => {
                self.lcd.write_line(0, lang.incoming);
                self.lcd.write_line(1, self.modem.active_number_str());
                self.lcd.write_softkeys("Answer", "Reject");
            }
            Screen::InCall => {
                self.lcd.write_line(0, self.modem.active_number_str());
                let secs = self.timer.call_duration_secs();
                let mut tbuf = [b' '; 12];
                let mins = (secs / 60).min(99);
                let rem = secs % 60;
                tbuf[0] = b'0' + (mins / 10) as u8;
                tbuf[1] = b'0' + (mins % 10) as u8;
                tbuf[2] = b':';
                tbuf[3] = b'0' + (rem / 10) as u8;
                tbuf[4] = b'0' + (rem % 10) as u8;
                let ts = core::str::from_utf8(&tbuf[..5]).unwrap_or("00:00");
                self.lcd.write_line(1, ts);
                self.lcd.write_softkeys("", "End");
            }
            Screen::MainMenu => {
                self.lcd.write_line(0, lang.menu);
                let item = match self.menu_idx {
                    0 => lang.phonebook,
                    1 => lang.sms,
                    2 => lang.call_lists,
                    _ => lang.settings,
                };
                self.lcd.write_line(1, item);
                self.lcd.write_softkeys("OK", "Back");
            }
            Screen::Phonebook => {
                self.lcd.write_line(0, lang.phonebook);
                if let Some(c) = self.nth_used_contact(self.sub_idx).copied() {
                    self.lcd.write_line(1, c.name_str());
                    self.lcd.write_softkeys("Call", "Back");
                } else {
                    self.lcd.write_line(1, lang.no_entries);
                    self.lcd.write_softkeys("", "Back");
                }
            }
            Screen::SmsMenu => {
                self.lcd.write_line(0, lang.sms);
                self.lcd
                    .write_line(1, if self.sub_idx == 0 { "Inbox" } else { "Write SMS" });
                self.lcd.write_softkeys("OK", "Back");
            }
            Screen::SmsInbox => {
                self.lcd.write_line(0, "Inbox");
                if let Some(idx) = self.nth_used_sms_index(self.sub_idx) {
                    self.lcd.write_line(1, self.fs.sms[idx].body_str());
                } else {
                    self.lcd.write_line(1, lang.no_entries);
                }
                self.lcd.write_softkeys("Read", "Back");
            }
            Screen::SmsCompose => {
                self.lcd.write_line(0, "Write SMS");
                let text = self.multitap.as_str();
                let tail = if text.len() > 12 {
                    &text[text.len() - 12..]
                } else {
                    text
                };
                self.lcd.write_line(1, tail);
                self.lcd.write_softkeys("Send", "Back");
            }
            Screen::SmsSentNotice => {
                self.lcd.write_line(0, lang.sms);
                self.lcd.write_line(1, lang.sent);
                self.lcd.write_softkeys("OK", "");
            }
            Screen::CallLogMenu => {
                self.lcd.write_line(0, lang.call_lists);
                let item = match self.sub_idx {
                    0 => lang.dialed,
                    1 => lang.received,
                    _ => lang.missed,
                };
                self.lcd.write_line(1, item);
                self.lcd.write_softkeys("OK", "Back");
            }
            Screen::CallLogView(kind) => {
                let (title, list): (&str, &[c11_kernel::c11fs::CallRecord]) = match kind {
                    CallLogKind::Dialed => (lang.dialed, &self.fs.dialed),
                    CallLogKind::Received => (lang.received, &self.fs.received),
                    CallLogKind::Missed => (lang.missed, &self.fs.missed),
                };
                self.lcd.write_line(0, title);
                let rec = list[self.sub_idx % list.len()];
                if rec.used {
                    self.lcd.write_line(1, rec.number_str());
                } else {
                    self.lcd.write_line(1, lang.no_entries);
                }
                self.lcd.write_softkeys("", "Back");
            }
            Screen::SettingsMenu => {
                self.lcd.write_line(0, lang.settings);
                let item = match self.sub_idx {
                    0 => lang.language,
                    1 => lang.ringtone,
                    2 => lang.silent,
                    3 => lang.color,
                    _ => "C11 Info",
                };
                self.lcd.write_line(1, item);
                self.lcd.write_softkeys("OK", "Back");
            }
            Screen::LanguageSelect => {
                self.lcd.write_line(0, lang.language);
                self.lcd.write_line(1, LANGUAGES[self.sub_idx % LANG_COUNT].name);
                self.lcd.write_softkeys("Set", "Back");
            }
            Screen::RingtoneSelect => {
                self.lcd.write_line(0, lang.ringtone);
                self.lcd
                    .write_line(1, RINGTONE_NAMES[self.sub_idx % RINGTONE_COUNT]);
                self.lcd.write_softkeys("Set", "Back");
            }
            Screen::ColorSelect => {
                self.lcd.write_line(0, lang.color);
                self.lcd
                    .write_line(1, CasingColor::from_u8(self.sub_idx as u8).name());
                self.lcd.write_softkeys("Set", "Back");
            }
            Screen::DeviceInfo => {
                self.lcd.write_line(0, "SIEMENS C11");
                self.lcd.write_line(1, "1800MHz 700");
                self.lcd.write_softkeys("", "Back");
            }
        }
    }
}

impl Default for C11Os {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boot_dial_sms_and_language_flow() {
        let mut os = C11Os::new();
        os.boot();
        assert_eq!(os.lcd.line_str(0), "SIEMENS 1800");
        assert_eq!(os.lcd.line_str(1), "C11 GSM1800 ");

        // Dial 112
        os.handle_key(KeyEvent::press(Key::Num1));
        os.handle_key(KeyEvent::press(Key::Num1));
        os.handle_key(KeyEvent::press(Key::Num2));
        os.handle_key(KeyEvent::press(Key::Call));
        assert_eq!(os.screen, Screen::InCall);
        assert_eq!(os.fs.dialed[0].number_str(), "112");

        // End call
        os.handle_key(KeyEvent::press(Key::End));
        assert_eq!(os.screen, Screen::Standby);

        // Switch language to Deutsch (index 1)
        os.fs.set_language(1);
        os.render();
        assert_eq!(os.lcd.line_str(2), "Menu   Namen");

        // Lock and unlock keypad with long-press '#'
        os.handle_key(KeyEvent::long_press(Key::Hash));
        assert!(os.locked);
        os.handle_key(KeyEvent::long_press(Key::Hash));
        assert!(!os.locked);
    }
}
