//! Time: `Instant`, `sleep`, `timeout`, `interval`. Real timers are
//! async-io's; under `#[rt::test(paused)]` a virtual clock on the test
//! thread drives them instead (`Clock`).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt;
use std::future::Future;
use std::ops::{Add, AddAssign, Sub, SubAssign};
use std::panic::Location;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use smol::Timer;

thread_local! {
    static CLOCK: RefCell<Option<Arc<Clock>>> = const { RefCell::new(None) };
}

type Key = (std::time::Instant, u64);

/// The virtual clock of a paused test.
pub(crate) struct Clock {
    base: std::time::Instant,
    offset: Mutex<Duration>,
    timers: Mutex<BTreeMap<Key, Waker>>,
    ids: AtomicU64,
    holds: AtomicUsize,
}

pub(crate) struct ClockGuard(Arc<Clock>, Option<Arc<Clock>>);

impl std::ops::Deref for ClockGuard {
    type Target = Clock;
    fn deref(&self) -> &Clock {
        &self.0
    }
}

impl Drop for ClockGuard {
    fn drop(&mut self) {
        let prev = self.1.take();
        CLOCK.with(|c| *c.borrow_mut() = prev);
    }
}

pub(crate) struct Hold(Arc<Clock>);

impl Drop for Hold {
    fn drop(&mut self) {
        self.0.holds.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Clock {
    pub(crate) fn install() -> ClockGuard {
        let c = Arc::new(Clock {
            base: std::time::Instant::now(),
            offset: Mutex::new(Duration::ZERO),
            timers: Mutex::new(BTreeMap::new()),
            ids: AtomicU64::new(0),
            holds: AtomicUsize::new(0),
        });
        let prev = CLOCK.with(|s| s.replace(Some(c.clone())));
        ClockGuard(c, prev)
    }

    pub(crate) fn current() -> Option<Arc<Clock>> {
        CLOCK.with(|c| c.borrow().clone())
    }

    fn now(&self) -> std::time::Instant {
        self.base + *self.offset.lock().unwrap()
    }

    /// Time doesn't jump while held (blocking work is out).
    pub(crate) fn hold(self: &Arc<Self>) -> Hold {
        self.holds.fetch_add(1, Ordering::SeqCst);
        Hold(self.clone())
    }

    pub(crate) fn held(&self) -> bool {
        self.holds.load(Ordering::SeqCst) > 0
    }

    /// Moves to the earliest timer and wakes what is due. False: no timers.
    pub(crate) fn advance_to_next(&self) -> bool {
        let Some(at) = self.timers.lock().unwrap().keys().next().map(|k| k.0) else {
            return false;
        };
        let now = self.now();
        if at > now {
            *self.offset.lock().unwrap() += at - now;
        }
        self.fire();
        true
    }

    fn advance(&self, d: Duration) {
        *self.offset.lock().unwrap() += d;
        self.fire();
    }

    fn fire(&self) {
        let now = self.now();
        let due: Vec<Waker> = {
            let mut t = self.timers.lock().unwrap();
            let later = t.split_off(&(now, u64::MAX));
            std::mem::replace(&mut *t, later).into_values().collect()
        };
        for w in due {
            w.wake();
        }
    }
}

/// A point in time; follows the virtual clock in paused tests.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Instant(std::time::Instant);

impl Instant {
    pub fn now() -> Instant {
        Instant(
            Clock::current()
                .map(|c| c.now())
                .unwrap_or_else(std::time::Instant::now),
        )
    }
    pub fn from_std(i: std::time::Instant) -> Instant {
        Instant(i)
    }
    pub fn into_std(self) -> std::time::Instant {
        self.0
    }
    pub fn elapsed(&self) -> Duration {
        Instant::now().saturating_duration_since(*self)
    }
    pub fn duration_since(&self, earlier: Instant) -> Duration {
        self.0.saturating_duration_since(earlier.0)
    }
    pub fn saturating_duration_since(&self, earlier: Instant) -> Duration {
        self.0.saturating_duration_since(earlier.0)
    }
    pub fn checked_duration_since(&self, earlier: Instant) -> Option<Duration> {
        self.0.checked_duration_since(earlier.0)
    }
    pub fn checked_add(&self, d: Duration) -> Option<Instant> {
        self.0.checked_add(d).map(Instant)
    }
    pub fn checked_sub(&self, d: Duration) -> Option<Instant> {
        self.0.checked_sub(d).map(Instant)
    }
}

impl fmt::Debug for Instant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl Add<Duration> for Instant {
    type Output = Instant;
    fn add(self, d: Duration) -> Instant {
        Instant(self.0 + d)
    }
}
impl AddAssign<Duration> for Instant {
    fn add_assign(&mut self, d: Duration) {
        self.0 += d;
    }
}
impl Sub<Duration> for Instant {
    type Output = Instant;
    fn sub(self, d: Duration) -> Instant {
        Instant(self.0 - d)
    }
}
impl SubAssign<Duration> for Instant {
    fn sub_assign(&mut self, d: Duration) {
        self.0 -= d;
    }
}
impl Sub<Instant> for Instant {
    type Output = Duration;
    fn sub(self, other: Instant) -> Duration {
        self.0.saturating_duration_since(other.0)
    }
}
impl From<std::time::Instant> for Instant {
    fn from(i: std::time::Instant) -> Instant {
        Instant(i)
    }
}
impl From<Instant> for std::time::Instant {
    fn from(i: Instant) -> std::time::Instant {
        i.0
    }
}

enum Inner {
    Real(Timer),
    Virtual { clock: Arc<Clock>, key: Option<Key> },
}

/// A timer (`sleep`, `sleep_until`). Unpin; `reset` moves its deadline.
pub struct Sleep {
    deadline: Instant,
    inner: Inner,
    /// Where it was made: the wake counters count it there when it fires.
    at: &'static Location<'static>,
}

#[track_caller]
pub fn sleep(d: Duration) -> Sleep {
    sleep_until(Instant::now() + d)
}

#[track_caller]
pub fn sleep_until(deadline: Instant) -> Sleep {
    new_sleep(deadline, Location::caller())
}

fn new_sleep(deadline: Instant, at: &'static Location<'static>) -> Sleep {
    let inner = match Clock::current() {
        Some(clock) => Inner::Virtual { clock, key: None },
        None => Inner::Real(Timer::at(deadline.0)),
    };
    Sleep {
        deadline,
        inner,
        at,
    }
}

impl Sleep {
    pub fn deadline(&self) -> Instant {
        self.deadline
    }

    pub fn is_elapsed(&self) -> bool {
        Instant::now() >= self.deadline
    }

    /// Accepts `Pin<&mut Sleep>` callers too (`sleep.as_mut().reset(..)`).
    pub fn reset(self: Pin<&mut Self>, deadline: Instant) {
        let this = self.get_mut();
        this.deadline = deadline;
        match &mut this.inner {
            Inner::Real(t) => t.set_at(deadline.0),
            Inner::Virtual { clock, key } => {
                if let Some(k) = key.take() {
                    clock.timers.lock().unwrap().remove(&k);
                }
            }
        }
    }
}

impl Future for Sleep {
    type Output = ();
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let this = self.get_mut();
        let deadline = this.deadline.0;
        match &mut this.inner {
            Inner::Real(t) => Pin::new(t)
                .poll(cx)
                .map(|_| crate::wakes::count_timer(this.at)),
            Inner::Virtual { clock, key } => {
                let mut timers = clock.timers.lock().unwrap();
                if let Some(k) = key.take() {
                    timers.remove(&k);
                }
                if clock.now() >= deadline {
                    return Poll::Ready(());
                }
                let k = (deadline, clock.ids.fetch_add(1, Ordering::Relaxed));
                timers.insert(k, cx.waker().clone());
                *key = Some(k);
                Poll::Pending
            }
        }
    }
}

impl Drop for Sleep {
    fn drop(&mut self) {
        if let Inner::Virtual {
            clock,
            key: Some(k),
        } = &self.inner
        {
            clock.timers.lock().unwrap().remove(k);
        }
    }
}

/// `timeout` ran out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Elapsed(());

impl fmt::Display for Elapsed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("deadline has elapsed")
    }
}
impl std::error::Error for Elapsed {}

/// `f`, or `Elapsed` after `d` (`f` is polled first).
pub async fn timeout<F: Future>(d: Duration, f: F) -> Result<F::Output, Elapsed> {
    let s = sleep(d);
    smol::future::or(async { Ok(f.await) }, async {
        s.await;
        Err(Elapsed(()))
    })
    .await
}

/// `f`, or `Elapsed` at `deadline`.
pub async fn timeout_at<F: Future>(deadline: Instant, f: F) -> Result<F::Output, Elapsed> {
    let s = sleep_until(deadline);
    smol::future::or(async { Ok(f.await) }, async {
        s.await;
        Err(Elapsed(()))
    })
    .await
}

/// Moves the paused clock forward by `d` and lets the woken tasks run.
/// Panics outside a paused test.
pub async fn advance(d: Duration) {
    Clock::current()
        .expect("rt::time::advance needs #[rt::test(paused)]")
        .advance(d);
    super::yield_now().await;
}

/// What an `Interval` does after a late tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MissedTickBehavior {
    /// Catches up with ticks at once.
    #[default]
    Burst,
    /// The next tick is a full period after the late one.
    Delay,
    /// The next tick is the next one on the original schedule.
    Skip,
}

/// Ticks every period; the first tick is at once.
pub struct Interval {
    next: Instant,
    period: Duration,
    missed: MissedTickBehavior,
    /// Where it was made, for the wake counters.
    at: &'static Location<'static>,
}

#[track_caller]
pub fn interval(period: Duration) -> Interval {
    interval_at(Instant::now(), period)
}

#[track_caller]
pub fn interval_at(start: Instant, period: Duration) -> Interval {
    assert!(!period.is_zero(), "interval period must be non-zero");
    Interval {
        next: start,
        period,
        missed: MissedTickBehavior::Burst,
        at: Location::caller(),
    }
}

impl Interval {
    pub fn set_missed_tick_behavior(&mut self, b: MissedTickBehavior) {
        self.missed = b;
    }

    pub fn period(&self) -> Duration {
        self.period
    }

    /// Waits for the next tick (cancel safe: nothing changes until it fires).
    pub async fn tick(&mut self) -> Instant {
        let at = self.next;
        new_sleep(at, self.at).await;
        let now = Instant::now();
        // Late by more than 5 ms counts as missed (as tokio).
        self.next = if now > at + Duration::from_millis(5) {
            match self.missed {
                MissedTickBehavior::Burst => at + self.period,
                MissedTickBehavior::Delay => now + self.period,
                MissedTickBehavior::Skip => {
                    let n = (now - at).as_nanos() / self.period.as_nanos() + 1;
                    at + self.period * n as u32
                }
            }
        } else {
            at + self.period
        };
        at
    }

    /// The next tick is a full period from now.
    pub fn reset(&mut self) {
        self.next = Instant::now() + self.period;
    }
}

pub use std::time::Duration;
