use c11_drivers::keypad::KeyEvent;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KernelEvent {
    Key(KeyEvent),
    Tick(u32),
    IncomingCall([u8; 16], u8),
    IncomingSms,
    BatteryLow,
}

/// Fixed-capacity ring buffer for hardware/OS events (zero heap).
pub struct EventQueue<const N: usize> {
    buf: [Option<KernelEvent>; N],
    head: usize,
    tail: usize,
    len: usize,
}

impl<const N: usize> EventQueue<N> {
    pub const fn new() -> Self {
        Self {
            buf: [None; N],
            head: 0,
            tail: 0,
            len: 0,
        }
    }

    pub fn push(&mut self, ev: KernelEvent) -> bool {
        if self.len >= N {
            return false;
        }
        self.buf[self.tail] = Some(ev);
        self.tail = (self.tail + 1) % N;
        self.len += 1;
        true
    }

    pub fn pop(&mut self) -> Option<KernelEvent> {
        if self.len == 0 {
            return None;
        }
        let ev = self.buf[self.head].take();
        self.head = (self.head + 1) % N;
        self.len -= 1;
        ev
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl<const N: usize> Default for EventQueue<N> {
    fn default() -> Self {
        Self::new()
    }
}
