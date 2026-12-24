pub mod sleep;
pub use sleep::*;

use std::{
    cmp::Ordering,
    collections::BinaryHeap,
    sync::{ Condvar, Mutex },
    task::Waker,
    time::Instant,
};

use uuid::Uuid;

pub struct TimerEntry {
    id: Uuid,
    deadline: Instant,
    waker: Waker,
}

impl PartialEq for TimerEntry {
    fn eq(&self, other: &Self) -> bool {
        self.deadline == other.deadline
    }
}

impl Eq for TimerEntry {}

impl PartialOrd for TimerEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for TimerEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        other.deadline.cmp(&self.deadline)
    }
}

struct TimerState {
    heap: BinaryHeap<TimerEntry>,
    shutdown: bool,
}

pub struct Timer {
    state: Mutex<TimerState>,
    condvar: Condvar,
}
impl Timer {
    pub fn new() -> Self {
        Self {
            state: Mutex::new(TimerState { heap: BinaryHeap::new(), shutdown: false }),
            condvar: Condvar::new(),
        }
    }

    pub fn remove(&self, id: Uuid) {
        let mut state = self.state.lock().unwrap();

        state.heap.retain(|entry| entry.id != id);

        self.condvar.notify_one();
    }

    pub fn register(&self, id: Uuid, deadline: Instant, waker: Waker) {
        let mut state = self.state.lock().unwrap();

        if state.shutdown {
            return;
        }

        state.heap.retain(|entry| entry.id != id);

        state.heap.push(TimerEntry {
            id,
            deadline,
            waker,
        });

        self.condvar.notify_one();
    }

    pub fn shutdown(&self) {
        let mut state = self.state.lock().unwrap();

        state.shutdown = true;
        self.condvar.notify_one(); // Must be notify all for multi-threaded
    }

    pub fn wake_expired(&self) {
        loop {
            let mut state = self.state.lock().unwrap();

            while state.heap.is_empty() && !state.shutdown {
                state = self.condvar.wait(state).unwrap();
            }

            if state.shutdown {
                return;
            }

            let earliest = state.heap.peek().unwrap();
            let now = Instant::now();

            if earliest.deadline <= now {
                let entry = state.heap.pop().unwrap();

                // Never wake a task while holding the timer mutex.
                drop(state);

                entry.waker.wake();
            } else {
                let remaining = earliest.deadline - now;

                let (guard, _) = self.condvar.wait_timeout(state, remaining).unwrap();

                drop(guard);
            }
        }
    }
}
