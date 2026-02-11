use std::cmp::Reverse;
use std::collections::BinaryHeap;
use tokio::time::Instant;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Timer {
    pub id: Uuid,
    pub fire_at: Instant,
    pub context: String,
    pub task_id: Option<Uuid>,
}

struct TimerEntry {
    fire_at: Instant,
    timer: Timer,
}

impl PartialEq for TimerEntry {
    fn eq(&self, other: &Self) -> bool {
        self.fire_at == other.fire_at
    }
}

impl Eq for TimerEntry {}

impl PartialOrd for TimerEntry {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for TimerEntry {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Reverse so BinaryHeap becomes a min-heap (soonest first)
        Reverse(self.fire_at).cmp(&Reverse(other.fire_at))
    }
}

pub struct Scheduler {
    heap: BinaryHeap<TimerEntry>,
}

impl Scheduler {
    pub fn new() -> Self {
        Self {
            heap: BinaryHeap::new(),
        }
    }

    pub fn add(&mut self, seconds: u64, context: String, task_id: Option<Uuid>) -> Uuid {
        let id = Uuid::new_v4();
        let fire_at = Instant::now() + std::time::Duration::from_secs(seconds);
        self.heap.push(TimerEntry {
            fire_at,
            timer: Timer {
                id,
                fire_at,
                context,
                task_id,
            },
        });
        id
    }

    pub fn next_deadline(&self) -> Option<Instant> {
        self.heap.peek().map(|e| e.fire_at)
    }

    pub fn fire_due(&mut self) -> Vec<Timer> {
        let now = Instant::now();
        let mut fired = Vec::new();
        while let Some(entry) = self.heap.peek() {
            if entry.fire_at <= now {
                fired.push(self.heap.pop().unwrap().timer);
            } else {
                break;
            }
        }
        fired
    }

    pub fn count(&self) -> usize {
        self.heap.len()
    }
}
