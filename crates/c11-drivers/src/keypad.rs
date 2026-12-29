use c11_arch::mmio::ReadOnly;

const KEYPAD_BASE: usize = 0x5000_1000;
const KEYPAD_STATUS: usize = KEYPAD_BASE;
const KEYPAD_DATA: usize = KEYPAD_BASE + 0x04;

/// 18 physical keys on the 1998 Siemens C11 handset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Key {
    Num0 = 0,
    Num1 = 1,
    Num2 = 2,
    Num3 = 3,
    Num4 = 4,
    Num5 = 5,
    Num6 = 6,
    Num7 = 7,
    Num8 = 8,
    Num9 = 9,
    Star = 10,
    Hash = 11,
    SoftLeft = 12,
    SoftRight = 13,
    Up = 14,
    Down = 15,
    Call = 16,
    End = 17,
}

impl Key {
    pub const fn from_code(code: u32) -> Option<Self> {
        match code {
            0 => Some(Self::Num0),
            1 => Some(Self::Num1),
            2 => Some(Self::Num2),
            3 => Some(Self::Num3),
            4 => Some(Self::Num4),
            5 => Some(Self::Num5),
            6 => Some(Self::Num6),
            7 => Some(Self::Num7),
            8 => Some(Self::Num8),
            9 => Some(Self::Num9),
            10 => Some(Self::Star),
            11 => Some(Self::Hash),
            12 => Some(Self::SoftLeft),
            13 => Some(Self::SoftRight),
            14 => Some(Self::Up),
            15 => Some(Self::Down),
            16 => Some(Self::Call),
            17 => Some(Self::End),
            _ => None,
        }
    }

    pub const fn digit_char(&self) -> Option<u8> {
        match self {
            Self::Num0 => Some(b'0'),
            Self::Num1 => Some(b'1'),
            Self::Num2 => Some(b'2'),
            Self::Num3 => Some(b'3'),
            Self::Num4 => Some(b'4'),
            Self::Num5 => Some(b'5'),
            Self::Num6 => Some(b'6'),
            Self::Num7 => Some(b'7'),
            Self::Num8 => Some(b'8'),
            Self::Num9 => Some(b'9'),
            Self::Star => Some(b'*'),
            Self::Hash => Some(b'#'),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyEvent {
    pub key: Key,
    pub long_press: bool,
}

impl KeyEvent {
    pub const fn press(key: Key) -> Self {
        Self {
            key,
            long_press: false,
        }
    }

    pub const fn long_press(key: Key) -> Self {
        Self {
            key,
            long_press: true,
        }
    }
}

/// Hardware keypad matrix poller.
pub struct KeypadMatrix;

impl KeypadMatrix {
    pub const fn new() -> Self {
        Self
    }

    pub unsafe fn init(&mut self) {}

    pub unsafe fn poll(&mut self) -> Option<KeyEvent> {
        let status = ReadOnly::<u32>::new(KEYPAD_STATUS);
        if unsafe { status.read() } & 0x1 == 0 {
            return None;
        }
        let raw = unsafe { ReadOnly::<u32>::new(KEYPAD_DATA).read() };
        let key = Key::from_code(raw & 0x1F)?;
        let long_press = (raw & 0x80) != 0;
        Some(KeyEvent { key, long_press })
    }
}
