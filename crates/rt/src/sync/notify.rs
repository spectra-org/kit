use std::sync::Mutex;

use event_listener::Event;

/// Wakes waiting tasks. `notify_one` leaves a permit when nobody waits (the
/// next `notified` returns at once); `notify_waiters` wakes everyone waiting
/// now and leaves nothing.
#[derive(Default)]
pub struct Notify {
    state: Mutex<(bool, u64)>,
    event: Event,
}

impl Notify {
    pub fn new() -> Notify {
        Notify::default()
    }

    pub fn notify_one(&self) {
        self.state.lock().unwrap().0 = true;
        self.event.notify(1);
    }

    pub fn notify_waiters(&self) {
        self.state.lock().unwrap().1 += 1;
        self.event.notify(usize::MAX);
    }

    pub async fn notified(&self) {
        let start = self.state.lock().unwrap().1;
        loop {
            if self.take(start) {
                return;
            }
            let l = self.event.listen();
            if self.take(start) {
                return;
            }
            l.await;
        }
    }

    fn take(&self, start: u64) -> bool {
        let mut s = self.state.lock().unwrap();
        if s.0 {
            s.0 = false;
            true
        } else {
            s.1 != start
        }
    }
}
