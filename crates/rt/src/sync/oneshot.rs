//! One value, once. The receiver is a future (Unpin, so `&mut rx` works in
//! `select!`); it fails when the sender is dropped without sending.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

pub mod error {
    use std::fmt;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct RecvError(pub(crate) ());

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum TryRecvError {
        Empty,
        Closed,
    }

    impl fmt::Display for RecvError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("channel closed")
        }
    }
    impl std::error::Error for RecvError {}
    impl fmt::Display for TryRecvError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                TryRecvError::Empty => f.write_str("channel empty"),
                TryRecvError::Closed => f.write_str("channel closed"),
            }
        }
    }
    impl std::error::Error for TryRecvError {}
}

use error::{RecvError, TryRecvError};

struct Inner<T> {
    value: Option<T>,
    tx_gone: bool,
    rx_gone: bool,
    rx_waker: Option<Waker>,
    tx_waker: Option<Waker>,
}

pub struct Sender<T>(Arc<Mutex<Inner<T>>>);
pub struct Receiver<T>(Arc<Mutex<Inner<T>>>);

pub fn channel<T>() -> (Sender<T>, Receiver<T>) {
    let inner = Arc::new(Mutex::new(Inner {
        value: None,
        tx_gone: false,
        rx_gone: false,
        rx_waker: None,
        tx_waker: None,
    }));
    (Sender(inner.clone()), Receiver(inner))
}

impl<T> Sender<T> {
    /// Fails (giving the value back) when the receiver is gone.
    pub fn send(self, value: T) -> Result<(), T> {
        let waker = {
            let mut i = self.0.lock().unwrap();
            if i.rx_gone {
                return Err(value);
            }
            i.value = Some(value);
            i.rx_waker.take()
        };
        if let Some(w) = waker {
            w.wake();
        }
        Ok(())
    }

    pub fn is_closed(&self) -> bool {
        self.0.lock().unwrap().rx_gone
    }

    /// Waits until the receiver is gone.
    pub async fn closed(&mut self) {
        std::future::poll_fn(|cx| {
            let mut i = self.0.lock().unwrap();
            if i.rx_gone {
                Poll::Ready(())
            } else {
                i.tx_waker = Some(cx.waker().clone());
                Poll::Pending
            }
        })
        .await
    }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        let waker = {
            let mut i = self.0.lock().unwrap();
            i.tx_gone = true;
            i.rx_waker.take()
        };
        if let Some(w) = waker {
            w.wake();
        }
    }
}

impl<T> Receiver<T> {
    pub fn try_recv(&mut self) -> Result<T, TryRecvError> {
        let mut i = self.0.lock().unwrap();
        match i.value.take() {
            Some(v) => Ok(v),
            None if i.tx_gone => Err(TryRecvError::Closed),
            None => Err(TryRecvError::Empty),
        }
    }

    pub fn close(&mut self) {
        let waker = {
            let mut i = self.0.lock().unwrap();
            i.rx_gone = true;
            i.tx_waker.take()
        };
        if let Some(w) = waker {
            w.wake();
        }
    }
}

impl<T> Future for Receiver<T> {
    type Output = Result<T, RecvError>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut i = self.0.lock().unwrap();
        if let Some(v) = i.value.take() {
            Poll::Ready(Ok(v))
        } else if i.tx_gone {
            Poll::Ready(Err(RecvError(())))
        } else {
            i.rx_waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

impl<T> Drop for Receiver<T> {
    fn drop(&mut self) {
        self.close();
    }
}
