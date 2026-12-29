use crate::cap::CapSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Ready,
    Blocked,
    Terminated,
}

#[derive(Debug, Clone, Copy)]
pub struct TaskControlBlock {
    pub id: u8,
    pub name: &'static str,
    pub priority: u8,
    pub caps: CapSet,
    pub state: TaskState,
}

impl TaskControlBlock {
    pub const fn new(id: u8, name: &'static str, priority: u8, caps: CapSet) -> Self {
        Self { id, name, priority, caps, state: TaskState::Ready }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchedError {
    TableFull,
}

/// Fixed-capacity priority scheduler for capability-isolated tasks.
pub struct Scheduler<const N: usize> {
    tasks: [Option<TaskControlBlock>; N],
    len: usize,
}

impl<const N: usize> Default for Scheduler<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Scheduler<N> {
    pub const fn new() -> Self {
        Self { tasks: [None; N], len: 0 }
    }

    pub fn spawn(&mut self, tcb: TaskControlBlock) -> Result<(), SchedError> {
        if self.len >= N {
            return Err(SchedError::TableFull);
        }
        self.tasks[self.len] = Some(tcb);
        self.len += 1;
        Ok(())
    }

    pub fn schedule_next(&self) -> Option<&TaskControlBlock> {
        let mut best: Option<&TaskControlBlock> = None;
        let mut i = 0;
        while i < self.len {
            if let Some(t) = &self.tasks[i] {
                if t.state == TaskState::Ready && best.is_none_or(|b| t.priority > b.priority) {
                    best = Some(t);
                }
            }
            i += 1;
        }
        best
    }

    pub fn set_state(&mut self, id: u8, state: TaskState) -> bool {
        let mut i = 0;
        while i < self.len {
            if let Some(t) = &mut self.tasks[i] {
                if t.id == id {
                    t.state = state;
                    return true;
                }
            }
            i += 1;
        }
        false
    }

    pub const fn count(&self) -> usize {
        self.len
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn priority_scheduler_picks_highest_ready_task() {
        let mut sched = Scheduler::<4>::new();
        sched.spawn(TaskControlBlock::new(1, "ui", 20, CapSet::DISPLAY)).unwrap();
        sched.spawn(TaskControlBlock::new(2, "telephony", 40, CapSet::MODEM)).unwrap();
        assert_eq!(sched.schedule_next().unwrap().id, 2);
        sched.set_state(2, TaskState::Blocked);
        assert_eq!(sched.schedule_next().unwrap().id, 1);
    }
}
