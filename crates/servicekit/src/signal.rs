use std::future::Future;
use std::pin::Pin;

/// Resolves on SIGTERM or SIGINT.
pub fn shutdown() -> anyhow::Result<Pin<Box<dyn Future<Output = ()>>>> {
    use spectra_rt::stream::StreamExt;
    let mut sigs =
        async_signal::Signals::new([async_signal::Signal::Term, async_signal::Signal::Int])?;
    Ok(Box::pin(async move {
        sigs.next().await;
    }))
}
