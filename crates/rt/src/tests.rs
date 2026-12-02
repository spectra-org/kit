use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use super::sync::{Notify, broadcast, mpsc, oneshot, watch};
use super::time::{self, Instant, MissedTickBehavior, sleep, timeout};
use super::{JoinSet, spawn, spawn_blocking, yield_now};

#[crate::test(paused)]
async fn paused_sleep_jumps_without_waiting() {
    let real = std::time::Instant::now();
    let start = Instant::now();
    sleep(Duration::from_secs(3600)).await;
    assert_eq!(start.elapsed(), Duration::from_secs(3600));
    assert!(real.elapsed() < Duration::from_secs(1));
}

#[crate::test(paused)]
async fn paused_timers_fire_in_order() {
    let (tx, mut rx) = mpsc::unbounded_channel();
    for s in [3u64, 1, 2] {
        let tx = tx.clone();
        spawn(async move {
            sleep(Duration::from_secs(s)).await;
            tx.send(s).unwrap();
        });
    }
    drop(tx);
    let mut got = vec![];
    while let Some(s) = rx.recv().await {
        got.push(s);
    }
    assert_eq!(got, [1, 2, 3]);
}

#[crate::test(paused)]
async fn timeout_elapses_or_passes() {
    assert!(
        timeout(Duration::from_secs(1), sleep(Duration::from_secs(2)))
            .await
            .is_err()
    );
    assert_eq!(timeout(Duration::from_secs(2), async { 5 }).await, Ok(5));
}

#[crate::test(paused)]
async fn advance_moves_the_clock() {
    let start = Instant::now();
    let h = spawn(sleep(Duration::from_millis(10)));
    yield_now().await;
    time::advance(Duration::from_millis(9)).await;
    assert!(!h.is_finished());
    time::advance(Duration::from_millis(1)).await;
    h.await.unwrap();
    assert_eq!(start.elapsed(), Duration::from_millis(10));
}

#[crate::test(paused)]
async fn interval_ticks_at_once_then_each_period() {
    let start = Instant::now();
    let mut t = time::interval(Duration::from_secs(5));
    t.set_missed_tick_behavior(MissedTickBehavior::Delay);
    assert_eq!(t.tick().await, start);
    assert_eq!(t.tick().await, start + Duration::from_secs(5));
    sleep(Duration::from_secs(12)).await;
    // Late: Delay starts a fresh period from now.
    t.tick().await;
    assert_eq!(t.tick().await, start + Duration::from_secs(22));
}

#[crate::test(paused)]
async fn sleep_reset_moves_the_deadline() {
    let start = Instant::now();
    let mut s = std::pin::pin!(sleep(Duration::from_secs(1)));
    s.as_mut().reset(start + Duration::from_secs(4));
    s.await;
    assert_eq!(start.elapsed(), Duration::from_secs(4));
}

#[crate::test]
async fn real_time_sleep_waits() {
    let start = Instant::now();
    sleep(Duration::from_millis(20)).await;
    assert!(start.elapsed() >= Duration::from_millis(20));
}

#[crate::test]
async fn broadcast_lags_and_closes() {
    let (tx, mut rx) = broadcast::channel(2);
    for i in 0..4 {
        tx.send(i).unwrap();
    }
    assert_eq!(rx.recv().await, Err(broadcast::error::RecvError::Lagged(2)));
    assert_eq!(rx.recv().await, Ok(2));
    assert_eq!(rx.recv().await, Ok(3));
    let mut late = tx.subscribe();
    tx.send(9).unwrap();
    assert_eq!(late.recv().await, Ok(9));
    drop(tx);
    assert_eq!(rx.recv().await, Ok(9));
    assert_eq!(rx.recv().await, Err(broadcast::error::RecvError::Closed));
}

#[crate::test]
async fn broadcast_without_receivers_is_an_error() {
    let (tx, rx) = broadcast::channel::<u8>(4);
    drop(rx);
    assert!(tx.send(1).is_err());
    let mut rx = tx.subscribe();
    tx.send(2).unwrap();
    assert_eq!(rx.try_recv(), Ok(2));
}

#[crate::test]
async fn watch_wakes_on_change() {
    let (tx, mut rx) = watch::channel(1);
    let h = spawn(async move {
        rx.changed().await.unwrap();
        *rx.borrow_and_update()
    });
    yield_now().await;
    tx.send_replace(2);
    assert_eq!(h.await.unwrap(), 2);
    let mut rx = tx.subscribe();
    assert!(!rx.has_changed().unwrap());
    tx.send_if_modified(|v| {
        *v = 3;
        true
    });
    rx.changed().await.unwrap();
    assert_eq!(*rx.borrow(), 3);
    drop(tx);
    assert!(rx.changed().await.is_err());
}

#[crate::test]
async fn oneshot_sends_or_fails() {
    let (tx, rx) = oneshot::channel();
    tx.send(4).unwrap();
    assert_eq!(rx.await, Ok(4));
    let (tx, rx) = oneshot::channel::<u8>();
    drop(tx);
    assert!(rx.await.is_err());
    let (tx, rx) = oneshot::channel();
    drop(rx);
    assert_eq!(tx.send(1), Err(1));
}

#[crate::test]
async fn notify_one_leaves_a_permit() {
    let n = Notify::new();
    n.notify_one();
    n.notified().await;
    let n = Arc::new(n);
    let n2 = n.clone();
    let h = spawn(async move { n2.notified().await });
    yield_now().await;
    n.notify_waiters();
    h.await.unwrap();
}

#[crate::test]
async fn join_handle_abort_and_panic() {
    let h = spawn(std::future::pending::<()>());
    h.abort();
    assert!(h.await.unwrap_err().is_cancelled());
    let h = spawn(async { panic!("boom") });
    assert!(h.await.unwrap_err().is_panic());
}

#[crate::test]
async fn dropped_handle_keeps_running() {
    let n = Arc::new(AtomicUsize::new(0));
    let n2 = n.clone();
    drop(spawn(async move {
        n2.fetch_add(1, Ordering::SeqCst);
    }));
    for _ in 0..10 {
        yield_now().await;
    }
    assert_eq!(n.load(Ordering::SeqCst), 1);
}

#[crate::test(paused)]
async fn spawn_blocking_holds_the_clock() {
    let start = Instant::now();
    let v = spawn_blocking(|| {
        std::thread::sleep(Duration::from_millis(30));
        7
    })
    .await
    .unwrap();
    assert_eq!(v, 7);
    assert_eq!(start.elapsed(), Duration::ZERO);
}

#[crate::test]
async fn join_set_joins_and_aborts_on_drop() {
    let mut set = JoinSet::new();
    set.spawn(async { 1 });
    set.spawn(async { 2 });
    let mut got = vec![
        set.join_next().await.unwrap().unwrap(),
        set.join_next().await.unwrap().unwrap(),
    ];
    got.sort();
    assert_eq!(got, [1, 2]);
    assert!(set.join_next().await.is_none());
}

#[crate::test(paused)]
async fn select_runs_the_first_ready_branch() {
    let (tx, mut rx) = mpsc::unbounded_channel::<u8>();
    tx.send(1).unwrap();
    let mut seen = vec![];
    for _ in 0..3 {
        crate::select! {
            Some(v) = rx.recv() => seen.push(v),
            _ = sleep(Duration::from_secs(1)) => { seen.push(0); continue; }
        }
    }
    assert_eq!(seen, [1, 0, 0]);
}

#[crate::test(paused)]
async fn select_drops_a_branch_whose_pattern_fails() {
    let (tx, mut rx) = mpsc::unbounded_channel::<u8>();
    drop(tx);
    let start = Instant::now();
    let r = crate::select! {
        Some(v) = rx.recv() => v,
        () = sleep(Duration::from_secs(2)) => 9,
    };
    assert_eq!(r, 9);
    assert_eq!(start.elapsed(), Duration::from_secs(2));
}

#[crate::test]
async fn select_conditions_and_else() {
    let ready = false;
    let r = crate::select! {
        v = async { 1 }, if ready => v,
        else => 2,
    };
    assert_eq!(r, 2);
}

#[crate::test]
async fn select_body_may_return() -> Result<(), String> {
    let r: Result<u8, String> = Ok(1);
    crate::select! {
        v = async { r } => { v?; }
    }
    Ok(())
}
