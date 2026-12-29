#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IrqSource {
    TimerTick,
    Keypad,
    Modem,
    ServiceUart,
    Pmu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IrqError {
    RingFull,
}

/// Bounded zero-allocation hardware IRQ ring buffer.
pub struct IrqRing<const N: usize> {
    buf: [Option<IrqSource>; N],
    head: usize,
    tail: usize,
    len: usize,
}

impl<const N: usize> Default for IrqRing<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> IrqRing<N> {
    pub const fn new() -> Self {
        Self { buf: [None; N], head: 0, tail: 0, len: 0 }
    }

    pub fn raise(&mut self, src: IrqSource) -> Result<(), IrqError> {
        if self.len >= N {
            return Err(IrqError::RingFull);
        }
        self.buf[self.tail] = Some(src);
        self.tail = (self.tail + 1) % N;
        self.len += 1;
        Ok(())
    }

    pub fn poll(&mut self) -> Option<IrqSource> {
        if self.len == 0 {
            return None;
        }
        let src = self.buf[self.head].take();
        self.head = (self.head + 1) % N;
        self.len -= 1;
        src
    }

    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn irq_ring_fifo() {
        let mut ring = IrqRing::<2>::new();
        assert!(ring.raise(IrqSource::Keypad).is_ok());
        assert!(ring.raise(IrqSource::Modem).is_ok());
        assert_eq!(ring.raise(IrqSource::TimerTick), Err(IrqError::RingFull));
        assert_eq!(ring.poll(), Some(IrqSource::Keypad));
        assert_eq!(ring.poll(), Some(IrqSource::Modem));
        assert!(ring.is_empty());
    }
}
