pub const MAX_TASKS: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Empty,
    Ready,
    Sleeping,
}

#[derive(Debug, Clone, Copy)]
pub struct TaskSlot {
    pub id: u8,
    pub priority: u8,
    pub state: TaskState,
    pub runs: u32,
}

impl TaskSlot {
    pub const fn empty() -> Self {
        Self {
            id: 0,
            priority: 0,
            state: TaskState::Empty,
            runs: 0,
        }
    }
}

/// 12-slot static priority cooperative RTOS task scheduler.
pub struct Scheduler {
    slots: [TaskSlot; MAX_TASKS],
}

impl Scheduler {
    pub const fn new() -> Self {
        Self {
            slots: [TaskSlot::empty(); MAX_TASKS],
        }
    }

    pub fn spawn(&mut self, id: u8, priority: u8) -> bool {
        let mut i = 0;
        while i < MAX_TASKS {
            if self.slots[i].state == TaskState::Empty {
                self.slots[i] = TaskSlot {
                    id,
                    priority,
                    state: TaskState::Ready,
                    runs: 0,
                };
                return true;
            }
            i += 1;
        }
        false
    }

    pub fn next_ready(&mut self) -> Option<u8> {
        let mut best_idx: Option<usize> = None;
        let mut best_prio: u8 = 0;
        let mut i = 0;
        while i < MAX_TASKS {
            let slot = self.slots[i];
            if slot.state == TaskState::Ready && (best_idx.is_none() || slot.priority > best_prio) {
                best_idx = Some(i);
                best_prio = slot.priority;
            }
            i += 1;
        }
        if let Some(idx) = best_idx {
            self.slots[idx].runs = self.slots[idx].runs.saturating_add(1);
            Some(self.slots[idx].id)
        } else {
            None
        }
    }
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new()
    }
}
