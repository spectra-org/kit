//! Watch: one current value; receivers wait for it to change. A new or
//! subscribed receiver has seen the value it starts with.

use std::ops::Deref;
use std::sync::{Arc, RwLock, RwLockReadGuard};

use event_listener::Event;

pub mod error {
    use std::fmt;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct RecvError(pub(crate) ());

    #[derive(PartialEq, Eq, Clone, Copy)]
    pub struct SendError<T>(pub T);

    impl fmt::Display for RecvError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("channel closed")
        }
    }
    impl std::error::Error for RecvError {}
    impl<T> fmt::Debug for SendError<T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("SendError(..)")
        }
    }
    impl<T> fmt::Display for SendError<T> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("channel closed")
        }
    }
    impl<T> std::error::Error for SendError<T> {}
}

use error::{RecvError, SendError};

struct State<T> {
    value: T,
    version: u64,
    senders: usize,
    receivers: usize,
}

struct Shared<T> {
    state: RwLock<State<T>>,
    event: Event,
}

pub struct Sender<T> {
    shared: Arc<Shared<T>>,
}

pub struct Receiver<T> {
    shared: Arc<Shared<T>>,
    seen: u64,
}

/// A read borrow of the current value (hold it briefly: senders wait).
pub struct Ref<'a, T>(RwLockReadGuard<'a, State<T>>);

impl<T> Deref for Ref<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0.value
    }
}

pub fn channel<T>(init: T) -> (Sender<T>, Receiver<T>) {
    let shared = Arc::new(Shared {
        state: RwLock::new(State {
            value: init,
            version: 0,
            senders: 1,
            receivers: 1,
        }),
        event: Event::new(),
    });
    (
        Sender {
            shared: shared.clone(),
        },
        Receiver { shared, seen: 0 },
    )
}

impl<T> Sender<T> {
    /// Stores `value` and wakes the receivers; fails (value not stored) when
    /// there are none.
    pub fn send(&self, value: T) -> Result<(), SendError<T>> {
        {
            let mut s = self.shared.state.write().unwrap();
            if s.receivers == 0 {
                return Err(SendError(value));
            }
            s.value = value;
            s.version += 1;
        }
        self.shared.event.notify(usize::MAX);
        Ok(())
    }

    /// Stores `value` even without receivers; gives the old one back.
    pub fn send_replace(&self, value: T) -> T {
        let old = {
            let mut s = self.shared.state.write().unwrap();
            s.version += 1;
            std::mem::replace(&mut s.value, value)
        };
        self.shared.event.notify(usize::MAX);
        old
    }

    pub fn send_modify(&self, f: impl FnOnce(&mut T)) {
        self.send_if_modified(|v| {
            f(v);
            true
        });
    }

    /// Changes the value in place; receivers wake only when `f` says it
    /// changed.
    pub fn send_if_modified(&self, f: impl FnOnce(&mut T) -> bool) -> bool {
        let changed = {
            let mut s = self.shared.state.write().unwrap();
            let changed = f(&mut s.value);
            if changed {
                s.version += 1;
            }
            changed
        };
        if changed {
            self.shared.event.notify(usize::MAX);
        }
        changed
    }

    pub fn borrow(&self) -> Ref<'_, T> {
        Ref(self.shared.state.read().unwrap())
    }

    pub fn subscribe(&self) -> Receiver<T> {
        let mut s = self.shared.state.write().unwrap();
        s.receivers += 1;
        Receiver {
            shared: self.shared.clone(),
            seen: s.version,
        }
    }

    pub fn receiver_count(&self) -> usize {
        self.shared.state.read().unwrap().receivers
    }

    pub fn is_closed(&self) -> bool {
        self.receiver_count() == 0
    }
}

impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        self.shared.state.write().unwrap().senders += 1;
        Sender {
            shared: self.shared.clone(),
        }
    }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        let last = {
            let mut s = self.shared.state.write().unwrap();
            s.senders -= 1;
            s.senders == 0
        };
        if last {
            self.shared.event.notify(usize::MAX);
        }
    }
}

impl<T> Receiver<T> {
    pub fn borrow(&self) -> Ref<'_, T> {
        Ref(self.shared.state.read().unwrap())
    }

    /// The current value, now counted as seen.
    pub fn borrow_and_update(&mut self) -> Ref<'_, T> {
        let g = self.shared.state.read().unwrap();
        self.seen = g.version;
        Ref(g)
    }

    pub fn has_changed(&self) -> Result<bool, RecvError> {
        let s = self.shared.state.read().unwrap();
        if s.version != self.seen {
            Ok(true)
        } else if s.senders == 0 {
            Err(RecvError(()))
        } else {
            Ok(false)
        }
    }

    pub fn mark_unchanged(&mut self) {
        self.seen = self.shared.state.read().unwrap().version;
    }

    pub fn mark_changed(&mut self) {
        self.seen = self.seen.wrapping_sub(1);
    }

    /// Waits for a value not seen yet and counts it as seen; fails once every
    /// sender is gone (cancel safe).
    pub async fn changed(&mut self) -> Result<(), RecvError> {
        loop {
            if self.check()? {
                return Ok(());
            }
            let l = self.shared.event.listen();
            if self.check()? {
                return Ok(());
            }
            l.await;
        }
    }

    /// Waits until `f` holds for the current value (checked at once, then on
    /// each change); the value counts as seen.
    pub async fn wait_for(
        &mut self,
        mut f: impl FnMut(&T) -> bool,
    ) -> Result<Ref<'_, T>, RecvError> {
        loop {
            {
                let g = self.shared.state.read().unwrap();
                self.seen = g.version;
                if f(&g.value) {
                    break;
                }
            }
            self.changed().await?;
        }
        Ok(Ref(self.shared.state.read().unwrap()))
    }

    fn check(&mut self) -> Result<bool, RecvError> {
        let s = self.shared.state.read().unwrap();
        if s.version != self.seen {
            self.seen = s.version;
            Ok(true)
        } else if s.senders == 0 {
            Err(RecvError(()))
        } else {
            Ok(false)
        }
    }
}

impl<T> Clone for Receiver<T> {
    fn clone(&self) -> Self {
        self.shared.state.write().unwrap().receivers += 1;
        Receiver {
            shared: self.shared.clone(),
            seen: self.seen,
        }
    }
}

impl<T> Drop for Receiver<T> {
    fn drop(&mut self) {
        self.shared.state.write().unwrap().receivers -= 1;
    }
}
