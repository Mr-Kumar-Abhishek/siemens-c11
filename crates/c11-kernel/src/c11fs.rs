use c11_drivers::flash::{FlashError, NorFlash};

/// Exact GSMArena Siemens C11 storage quotas.
pub const MAX_CONTACTS: usize = 50;
pub const MAX_DIALED: usize = 5;
pub const MAX_RECEIVED: usize = 4;
pub const MAX_MISSED: usize = 4;
pub const MAX_SMS: usize = 15;
pub const MAX_LANGUAGES: usize = 20;

const FS_MAGIC: u32 = 0x5343_3131; // "SC11"
const FS_FLASH_OFFSET: usize = 0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum CasingColor {
    Blue = 0,
    Red = 1,
    Grey = 2,
}

impl CasingColor {
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Red,
            2 => Self::Grey,
            _ => Self::Blue,
        }
    }

    pub const fn name(&self) -> &'static str {
        match self {
            Self::Blue => "Blue",
            Self::Red => "Red",
            Self::Grey => "Grey",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Contact {
    pub used: bool,
    pub name: [u8; 12],
    pub name_len: u8,
    pub number: [u8; 16],
    pub num_len: u8,
}

impl Contact {
    pub const fn empty() -> Self {
        Self {
            used: false,
            name: [0; 12],
            name_len: 0,
            number: [0; 16],
            num_len: 0,
        }
    }

    pub fn name_str(&self) -> &str {
        core::str::from_utf8(&self.name[..self.name_len as usize]).unwrap_or("")
    }

    pub fn number_str(&self) -> &str {
        core::str::from_utf8(&self.number[..self.num_len as usize]).unwrap_or("")
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CallRecord {
    pub used: bool,
    pub number: [u8; 16],
    pub num_len: u8,
    pub duration_secs: u16,
}

impl CallRecord {
    pub const fn empty() -> Self {
        Self {
            used: false,
            number: [0; 16],
            num_len: 0,
            duration_secs: 0,
        }
    }

    pub fn number_str(&self) -> &str {
        core::str::from_utf8(&self.number[..self.num_len as usize]).unwrap_or("")
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SmsMessage {
    pub used: bool,
    pub sender: [u8; 16],
    pub sender_len: u8,
    pub body: [u8; 64],
    pub body_len: u8,
    pub unread: bool,
    pub outgoing: bool,
}

impl SmsMessage {
    pub const fn empty() -> Self {
        Self {
            used: false,
            sender: [0; 16],
            sender_len: 0,
            body: [0; 64],
            body_len: 0,
            unread: false,
            outgoing: false,
        }
    }

    pub fn sender_str(&self) -> &str {
        core::str::from_utf8(&self.sender[..self.sender_len as usize]).unwrap_or("")
    }

    pub fn body_str(&self) -> &str {
        core::str::from_utf8(&self.body[..self.body_len as usize]).unwrap_or("")
    }
}

/// Siemens C11 non-volatile flash filesystem.
pub struct C11Fs {
    pub contacts: [Contact; MAX_CONTACTS],
    pub dialed: [CallRecord; MAX_DIALED],
    pub received: [CallRecord; MAX_RECEIVED],
    pub missed: [CallRecord; MAX_MISSED],
    pub sms: [SmsMessage; MAX_SMS],
    pub language_idx: u8,
    pub ringtone_idx: u8,
    pub casing_color: CasingColor,
    pub silent: bool,
}

impl C11Fs {
    pub const fn new() -> Self {
        Self {
            contacts: [Contact::empty(); MAX_CONTACTS],
            dialed: [CallRecord::empty(); MAX_DIALED],
            received: [CallRecord::empty(); MAX_RECEIVED],
            missed: [CallRecord::empty(); MAX_MISSED],
            sms: [SmsMessage::empty(); MAX_SMS],
            language_idx: 0,
            ringtone_idx: 0,
            casing_color: CasingColor::Blue,
            silent: false,
        }
    }

    pub fn seed_defaults(&mut self) {
        let _ = self.add_contact(b"Emergency", b"112");
        let _ = self.add_contact(b"Siemens Care", b"+49896360");
        let _ = self.add_contact(b"Voicemail", b"331");
        let _ = self.store_sms(b"SIEMENS", b"Welcome to Siemens C11!", true, false);
    }

    pub fn add_contact(&mut self, name: &[u8], number: &[u8]) -> bool {
        if name.is_empty() || number.is_empty() {
            return false;
        }
        let mut i = 0;
        while i < MAX_CONTACTS {
            if !self.contacts[i].used {
                let mut c = Contact::empty();
                c.used = true;
                let nl = name.len().min(12);
                c.name[..nl].copy_from_slice(&name[..nl]);
                c.name_len = nl as u8;
                let pl = number.len().min(16);
                c.number[..pl].copy_from_slice(&number[..pl]);
                c.num_len = pl as u8;
                self.contacts[i] = c;
                return true;
            }
            i += 1;
        }
        false
    }

    pub fn delete_contact(&mut self, idx: usize) -> bool {
        if idx < MAX_CONTACTS && self.contacts[idx].used {
            self.contacts[idx] = Contact::empty();
            true
        } else {
            false
        }
    }

    pub fn contact_count(&self) -> usize {
        self.contacts.iter().filter(|c| c.used).count()
    }

    fn push_call_record<const N: usize>(list: &mut [CallRecord; N], number: &[u8], duration_secs: u16) {
        let mut i = N - 1;
        while i > 0 {
            list[i] = list[i - 1];
            i -= 1;
        }
        let mut rec = CallRecord::empty();
        rec.used = true;
        let n = number.len().min(16);
        rec.number[..n].copy_from_slice(&number[..n]);
        rec.num_len = n as u8;
        rec.duration_secs = duration_secs;
        list[0] = rec;
    }

    pub fn log_dialed(&mut self, number: &[u8], duration_secs: u16) {
        Self::push_call_record(&mut self.dialed, number, duration_secs);
    }

    pub fn log_received(&mut self, number: &[u8], duration_secs: u16) {
        Self::push_call_record(&mut self.received, number, duration_secs);
    }

    pub fn log_missed(&mut self, number: &[u8]) {
        Self::push_call_record(&mut self.missed, number, 0);
    }

    pub fn store_sms(&mut self, sender: &[u8], body: &[u8], unread: bool, outgoing: bool) -> bool {
        let mut i = 0;
        while i < MAX_SMS {
            if !self.sms[i].used {
                let mut m = SmsMessage::empty();
                m.used = true;
                let sl = sender.len().min(16);
                m.sender[..sl].copy_from_slice(&sender[..sl]);
                m.sender_len = sl as u8;
                let bl = body.len().min(64);
                m.body[..bl].copy_from_slice(&body[..bl]);
                m.body_len = bl as u8;
                m.unread = unread;
                m.outgoing = outgoing;
                self.sms[i] = m;
                return true;
            }
            i += 1;
        }
        false
    }

    pub fn unread_sms_count(&self) -> usize {
        self.sms.iter().filter(|m| m.used && m.unread).count()
    }

    pub fn sms_count(&self) -> usize {
        self.sms.iter().filter(|m| m.used).count()
    }

    pub fn set_language(&mut self, idx: u8) {
        if (idx as usize) < MAX_LANGUAGES {
            self.language_idx = idx;
        }
    }

    pub fn crc32(data: &[u8]) -> u32 {
        let mut crc: u32 = 0xFFFF_FFFF;
        let mut i = 0;
        while i < data.len() {
            crc ^= data[i] as u32;
            let mut b = 0;
            while b < 8 {
                let mask = (crc & 1).wrapping_neg();
                crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
                b += 1;
            }
            i += 1;
        }
        !crc
    }

    /// Serialize compact settings + header (sector 0) with CRC32.
    pub fn save_to_flash(&self, flash: &mut impl NorFlash) -> Result<(), FlashError> {
        flash.erase_sector(0)?;
        let mut buf = [0u8; 16];
        buf[0..4].copy_from_slice(&FS_MAGIC.to_le_bytes());
        buf[4] = self.language_idx;
        buf[5] = self.ringtone_idx;
        buf[6] = self.casing_color as u8;
        buf[7] = if self.silent { 1 } else { 0 };
        buf[8] = self.contact_count() as u8;
        buf[9] = self.sms_count() as u8;
        let crc = Self::crc32(&buf[0..12]);
        buf[12..16].copy_from_slice(&crc.to_le_bytes());
        flash.write(FS_FLASH_OFFSET, &buf)
    }

    pub fn load_from_flash(&mut self, flash: &impl NorFlash) -> Result<bool, FlashError> {
        let mut buf = [0u8; 16];
        flash.read(FS_FLASH_OFFSET, &mut buf)?;
        let magic = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
        if magic != FS_MAGIC {
            return Ok(false);
        }
        let stored_crc = u32::from_le_bytes([buf[12], buf[13], buf[14], buf[15]]);
        if Self::crc32(&buf[0..12]) != stored_crc {
            return Ok(false);
        }
        self.set_language(buf[4]);
        self.ringtone_idx = buf[5] % 5;
        self.casing_color = CasingColor::from_u8(buf[6]);
        self.silent = buf[7] != 0;
        Ok(true)
    }
}

impl Default for C11Fs {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use c11_drivers::flash::RamFlash;

    #[test]
    fn enforces_exact_gsmarena_quotas() {
        let mut fs = C11Fs::new();
        for i in 0..MAX_CONTACTS {
            assert!(fs.add_contact(b"Contact", &[b'0' + (i % 10) as u8]));
        }
        // 51st contact must be rejected
        assert!(!fs.add_contact(b"Overflow", b"999"));
        assert_eq!(fs.contact_count(), 50);

        // Call logs: 5 dialed, 4 received, 4 missed
        for i in 0..7 {
            fs.log_dialed(&[b'1' + i], i as u16);
        }
        assert_eq!(fs.dialed.len(), 5);
        assert_eq!(fs.dialed[0].number_str(), "7");

        for i in 0..6 {
            fs.log_received(&[b'1' + i], 10);
            fs.log_missed(&[b'1' + i]);
        }
        assert_eq!(fs.received.len(), 4);
        assert_eq!(fs.missed.len(), 4);
        assert_eq!(fs.received[0].number_str(), "6");
        assert_eq!(fs.missed[0].number_str(), "6");
    }

    #[test]
    fn flash_crc32_roundtrip() {
        let mut flash = RamFlash::new();
        let mut fs = C11Fs::new();
        fs.set_language(7);
        fs.ringtone_idx = 3;
        fs.casing_color = CasingColor::Red;
        fs.silent = true;
        fs.save_to_flash(&mut flash).unwrap();

        let mut loaded = C11Fs::new();
        assert!(loaded.load_from_flash(&flash).unwrap());
        assert_eq!(loaded.language_idx, 7);
        assert_eq!(loaded.ringtone_idx, 3);
        assert_eq!(loaded.casing_color, CasingColor::Red);
        assert!(loaded.silent);
    }
}
