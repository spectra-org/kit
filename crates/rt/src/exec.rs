//! Tasks and the executor: an `async_executor::Executor` per runtime, found
//! through a thread-local (its threads) or a global (any other thread).

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::fmt;
use std::future::Future;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::pin::{Pin, pin};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::task::{Context, Poll, Wake, Waker};
use std::time::Duration;

use smol::future::FutureExt;
use smol::{Executor, Task};

use super::time::Clock;

thread_local! {
    static LOCAL: RefCell<Option<Arc<Executor<'static>>>> = const { RefCell::new(None) };
    static SELECT: Cell<usize> = const { Cell::new(0) };
}
static GLOBAL: OnceLock<Arc<Executor<'static>>> = OnceLock::new();

fn current() -> Option<Arc<Executor<'static>>> {
    LOCAL
        .with(|l| l.borrow().clone())
        .or_else(|| GLOBAL.get().cloned())
}

/// Makes `ex` this thread's executor until dropped.
struct Enter(Option<Arc<Executor<'static>>>);

fn enter(ex: &Arc<Executor<'static>>) -> Enter {
    Enter(LOCAL.with(|l| l.replace(Some(ex.clone()))))
}

impl Drop for Enter {
    fn drop(&mut self) {
        let prev = self.0.take();
        LOCAL.with(|l| *l.borrow_mut() = prev);
    }
}

/// A task that failed: it panicked or was aborted.
pub struct JoinError {
    // A Mutex so it is Sync (anyhow needs that).
    panic: Mutex<Option<Box<dyn Any + Send>>>,
}

impl JoinError {
    pub fn is_panic(&self) -> bool {
        self.panic.lock().unwrap().is_some()
    }
    pub fn is_cancelled(&self) -> bool {
        self.panic.lock().unwrap().is_none()
    }
    /// The panic payload (panics again when it was aborted).
    pub fn into_panic(self) -> Box<dyn Any + Send> {
        self.panic
            .into_inner()
            .unwrap()
            .expect("task was cancelled, not panicked")
    }
}

impl fmt::Debug for JoinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl fmt::Display for JoinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &*self.panic.lock().unwrap() {
            None => write!(f, "task was cancelled"),
            Some(p) => match p
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| p.downcast_ref::<String>().cloned())
            {
                Some(m) => write!(f, "task panicked: {m}"),
                None => write!(f, "task panicked"),
            },
        }
    }
}

impl std::error::Error for JoinError {}

#[derive(Default)]
struct Abort {
    aborted: AtomicBool,
    waker: Mutex<Option<Waker>>,
}

/// A spawned task. Dropping it detaches the task (it keeps running);
/// `abort` stops it at its next await. Awaiting it gives the output, or a
/// `JoinError` when it panicked or was aborted.
pub struct JoinHandle<T> {
    task: Option<Task<Result<T, JoinError>>>,
    abort: Arc<Abort>,
}

impl<T> JoinHandle<T> {
    pub fn abort(&self) {
        self.abort.aborted.store(true, Ordering::SeqCst);
        if let Some(w) = self.abort.waker.lock().unwrap().take() {
            w.wake();
        }
    }

    pub fn is_finished(&self) -> bool {
        self.task.as_ref().is_none_or(|t| t.is_finished())
    }
}

impl<T> Drop for JoinHandle<T> {
    fn drop(&mut self) {
        if let Some(t) = self.task.take() {
            t.detach();
        }
    }
}

impl<T> Future for JoinHandle<T> {
    type Output = Result<T, JoinError>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        match self.task.as_mut() {
            Some(t) => Pin::new(t).poll(cx),
            None => Poll::Ready(Err(JoinError {
                panic: Mutex::new(None),
            })),
        }
    }
}

/// Spawns `fut` on the current runtime (this thread's, else the daemon's,
/// else smol's global executor).
pub fn spawn<F>(fut: F) -> JoinHandle<F::Output>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    let abort = Arc::new(Abort::default());
    let flag = abort.clone();
    let mut fut = Box::pin(AssertUnwindSafe(fut).catch_unwind());
    let wrapped = std::future::poll_fn(move |cx| {
        if flag.aborted.load(Ordering::SeqCst) {
            return Poll::Ready(Err(JoinError {
                panic: Mutex::new(None),
            }));
        }
        *flag.waker.lock().unwrap() = Some(cx.waker().clone());
        if flag.aborted.load(Ordering::SeqCst) {
            return Poll::Ready(Err(JoinError {
                panic: Mutex::new(None),
            }));
        }
        fut.as_mut().poll(cx).map(|r| {
            r.map_err(|p| JoinError {
                panic: Mutex::new(Some(p)),
            })
        })
    });
    let task = match current() {
        Some(ex) => ex.spawn(wrapped),
        None => smol::spawn(wrapped),
    };
    JoinHandle {
        task: Some(task),
        abort,
    }
}

/// Runs `f` on the blocking thread pool. On the paused test clock, time does
/// not jump while it runs.
pub fn spawn_blocking<F, T>(f: F) -> JoinHandle<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    let hold = Clock::current().map(|c| c.hold());
    spawn(async move {
        let r = smol::unblock(move || catch_unwind(AssertUnwindSafe(f))).await;
        drop(hold);
        match r {
            Ok(v) => v,
            Err(p) => resume_unwind(p),
        }
    })
}

pub async fn yield_now() {
    smol::future::yield_now().await
}

/// Runs the daemon: `fut` on this thread plus a few worker threads for the
/// spawned tasks (one blocking call doesn't stall the others).
pub fn block_on<T>(fut: impl Future<Output = T>) -> T {
    let ex = Arc::new(Executor::new());
    let _ = GLOBAL.set(ex.clone());
    let (stop_tx, stop_rx) = smol::channel::bounded::<()>(1);
    let workers = std::thread::available_parallelism().map_or(2, |n| n.get().clamp(2, 4)) - 1;
    for i in 0..workers {
        let ex = ex.clone();
        let stop = stop_rx.clone();
        let _ = std::thread::Builder::new()
            .name(format!("spectra-rt-{i}"))
            .spawn(move || {
                let _e = enter(&ex);
                smol::block_on(ex.run(async {
                    let _ = stop.recv().await;
                }))
            });
    }
    let _e = enter(&ex);
    let out = smol::block_on(ex.run(fut));
    drop(stop_tx);
    out
}

struct Flag {
    woke: AtomicBool,
    unpark: parking::Unparker,
}

impl Wake for Flag {
    fn wake(self: Arc<Self>) {
        self.wake_by_ref()
    }
    fn wake_by_ref(self: &Arc<Self>) {
        self.woke.store(true, Ordering::SeqCst);
        self.unpark.unpark();
    }
}

/// The body of `#[rt::test]`: one thread runs `fut` and everything it spawns.
/// `paused`: the virtual clock; whenever nothing can run (and no blocking
/// work is out), it jumps to the next timer.
#[doc(hidden)]
pub fn __test<T>(paused: bool, fut: impl Future<Output = T>) -> T {
    let ex = Arc::new(Executor::new());
    let _e = enter(&ex);
    if !paused {
        return smol::block_on(ex.run(fut));
    }
    let clock = Clock::install();
    let (parker, unpark) = parking::pair();
    let flag = Arc::new(Flag {
        woke: AtomicBool::new(true),
        unpark,
    });
    let waker = Waker::from(flag.clone());
    let mut cx = Context::from_waker(&waker);
    let mut fut = pin!(ex.run(fut));
    loop {
        if flag.woke.swap(false, Ordering::SeqCst) {
            if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
                return v;
            }
            continue;
        }
        // Idle. A wake-up from another thread (I/O, a process, a blocking
        // task) may be on its way: give it a moment before time jumps.
        if parker.park_timeout(Duration::from_micros(200)) {
            continue;
        }
        if clock.held() || !clock.advance_to_next() {
            parker.park();
        }
    }
}

#[doc(hidden)]
pub fn __poll_fn<T, F: FnMut(&mut Context<'_>) -> Poll<T>>(f: F) -> std::future::PollFn<F> {
    std::future::poll_fn(f)
}

/// Where `select!` starts polling this time (turns, so no branch starves).
#[doc(hidden)]
pub fn __select_start(n: usize) -> usize {
    SELECT.with(|s| {
        let v = s.get().wrapping_add(1);
        s.set(v);
        v % n.max(1)
    })
}
