//! `brs serve`: the relay in the foreground, with every tool this build links in.

use std::sync::Arc;

use brs_relay::ServeOptions;

use crate::{VERSION, browsers, relay};

pub const BUILD_ID: &str = match option_env!("BRS_BUILD_ID") {
    Some(id) => id,
    None => VERSION,
};

async fn signalled() {
    #[cfg(unix)]
    {
        let Ok(mut term) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) else {
            return std::future::pending().await;
        };
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = term.recv() => {}
        }
    }
    #[cfg(not(unix))]
    let _ = tokio::signal::ctrl_c().await;
}

pub fn run() -> anyhow::Result<i32> {
    let spawned = std::env::var("BRS_MANAGED_RELAY").as_deref() == Ok("1");
    let options = ServeOptions {
        version: VERSION.into(),
        build_id: BUILD_ID.into(),
        installed: Some(Arc::new(browsers::with_extension)),
        ..ServeOptions::default()
    };
    let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build()?;
    runtime.block_on(async move {
        let handle = brs_relay::start(options, relay::local_tools()).await?;
        if !spawned {
            eprintln!("brs relay listening at http://127.0.0.1:{}", handle.port());
        }
        {
            let stop = signalled();
            tokio::pin!(stop);
            let stopped = handle.relay.stopped.notified();
            tokio::pin!(stopped);
            stopped.as_mut().enable();
            if !handle.relay.is_stopping() {
                tokio::select! {
                    _ = &mut stop => {}
                    _ = &mut stopped => {}
                }
            }
        }
        handle.stop();
        handle.wait().await;
        anyhow::Ok(())
    })?;
    Ok(0)
}
