use std::{path::Path, sync::Arc};

use crate::{
    core::observer::EventBus,
    daemon::run,
    service::mpris::{self, MprisPlayerProxy},
};

use tracing::error;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

mod core;
mod daemon;
mod service;

#[tokio::main]
async fn main() -> zbus::Result<()> {
    let file_appender = RollingFileAppender::new(Rotation::DAILY, "./logs", "daemon.log");
    let (non_block, _guard) = tracing_appender::non_blocking(file_appender);
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,daemon=debug,zbus=warn"));

    tracing_subscriber::registry()
        .with(env_filter)
        .with(fmt::layer().with_writer(non_block).with_ansi(true))
        .init();

    let conn = zbus::Connection::session().await?;
    let proxy = MprisPlayerProxy::builder(&conn)
        .destination("org.mpris.MediaPlayer2.sonora")
        .build()
        .await?;

    let bus = Arc::new(EventBus::new(64));

    let rx = bus.subscribe_raw();
    let _mpris_handler = tokio::spawn(mpris::command_service(rx, proxy.clone()));

    let uds = bus.clone();
    let _uds_handler = tokio::spawn(async move {
        let path = Path::new("/tmp/playr.sock");
        if let Err(err) = run(path, uds).await {
            error!("[daemon] server error : {err}");
        }
    });

    tokio::signal::ctrl_c().await?;

    Ok(())
}
