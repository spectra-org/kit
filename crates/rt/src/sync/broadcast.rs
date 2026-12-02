//! Broadcast: every receiver sees every value sent after it subscribed. A
//! ring of `capacity` values; a receiver that falls behind gets
//! `Lagged(skipped)` once and goes on from the oldest kept value. `send` never
//! waits; it fails only while there are no receivers.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use event_listener::Event;

pub mod error {
    use std::fmt;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum RecvError {
        Closed,
        Lagged(u64),
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum TryRecvError {
        Empty,
        Closed,
        Lagged(u64),
    }

    #[derive(PartialEq, Eq, Clone, Copy)]
    pub struct SendError<T>(pub T);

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

    impl fmt::Display for RecvError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                RecvError::Closed => f.write_str("channel closed"),
                RecvError::Lagged(n) => write!(f, "channel lagged by {n}"),
            }
        }
    }
    impl std::error::Error for RecvError {}

    impl fmt::Display for TryRecvError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                TryRecvError::Empty => f.write_str("channel empty"),
                TryRecvError::Closed => f.write_str("channel closed"),
                TryRecvError::Lagged(n) => write!(f, "channel lagged by {n}"),
            }
        }
    }
    impl std::error::Error for TryRecvError {}
}

use error::{RecvError, SendError, TryRecvError};

struct State<T> {
    buf: VecDeque<T>,
    /// Sequence number of `buf[0]`.
    head: u64,
    cap: usize,
    senders: usize,
    receivers: usize,
}

struct Shared<T> {
    state: Mutex<State<T>>,
    event: Event,
}

pub struct Sender<T> {
    shared: Arc<Shared<T>>,
}

pub struct Receiver<T> {
    shared: Arc<Shared<T>>,
    next: u64,
}

pub fn channel<T: Clone>(capacity: usize) -> (Sender<T>, Receiver<T>) {
    assert!(capacity > 0, "broadcast capacity must be > 0");
    let shared = Arc::new(Shared {
        state: Mutex::new(State {
            buf: VecDeque::with_capacity(capacity),
            head: 0,
            cap: capacity,
            senders: 1,
            receivers: 1,
        }),
        event: Event::new(),
    });
    (
        Sender {
            shared: shared.clone(),
        },
        Receiver { shared, next: 0 },
    )
}

impl<T> Sender<T> {
    /// Sends to every receiver; the number of receivers, or the value back
    /// when there are none.
    pub fn send(&self, value: T) -> Result<usize, SendError<T>> {
        let n = {
            let mut s = self.shared.state.lock().unwrap();
            if s.receivers == 0 {
                return Err(SendError(value));
            }
            s.buf.push_back(value);
            if s.buf.len() > s.cap {
                s.buf.pop_front();
                s.head += 1;
            }
            s.receivers
        };
        self.shared.event.notify(usize::MAX);
        Ok(n)
    }

    /// A receiver for the values sent from now on.
    pub fn subscribe(&self) -> Receiver<T> {
        let mut s = self.shared.state.lock().unwrap();
        s.receivers += 1;
        Receiver {
            shared: self.shared.clone(),
            next: s.head + s.buf.len() as u64,
        }
    }

    pub fn receiver_count(&self) -> usize {
        self.shared.state.lock().unwrap().receivers
    }
}

impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        self.shared.state.lock().unwrap().senders += 1;
        Sender {
            shared: self.shared.clone(),
        }
    }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        let last = {
            let mut s = self.shared.state.lock().unwrap();
            s.senders -= 1;
            s.senders == 0
        };
        if last {
            self.shared.event.notify(usize::MAX);
        }
    }
}

impl<T: Clone> Receiver<T> {
    pub fn try_recv(&mut self) -> Result<T, TryRecvError> {
        let s = self.shared.state.lock().unwrap();
        if self.next < s.head {
            let n = s.head - self.next;
            self.next = s.head;
            return Err(TryRecvError::Lagged(n));
        }
        let i = (self.next - s.head) as usize;
        if let Some(v) = s.buf.get(i) {
            self.next += 1;
            Ok(v.clone())
        } else if s.senders == 0 {
            Err(TryRecvError::Closed)
        } else {
            Err(TryRecvError::Empty)
        }
    }

    /// The next value (cancel safe).
    pub async fn recv(&mut self) -> Result<T, RecvError> {
        loop {
            match self.try_recv() {
                Ok(v) => return Ok(v),
                Err(TryRecvError::Lagged(n)) => return Err(RecvError::Lagged(n)),
                Err(TryRecvError::Closed) => return Err(RecvError::Closed),
                Err(TryRecvError::Empty) => {}
            }
            let l = self.shared.event.listen();
            match self.try_recv() {
                Ok(v) => return Ok(v),
                Err(TryRecvError::Lagged(n)) => return Err(RecvError::Lagged(n)),
                Err(TryRecvError::Closed) => return Err(RecvError::Closed),
                Err(TryRecvError::Empty) => l.await,
            }
        }
    }

    /// A new receiver at the newest value.
    pub fn resubscribe(&self) -> Receiver<T> {
        let mut s = self.shared.state.lock().unwrap();
        s.receivers += 1;
        Receiver {
            shared: self.shared.clone(),
            next: s.head + s.buf.len() as u64,
        }
    }
}

impl<T> Drop for Receiver<T> {
    fn drop(&mut self) {
        self.shared.state.lock().unwrap().receivers -= 1;
    }
}
