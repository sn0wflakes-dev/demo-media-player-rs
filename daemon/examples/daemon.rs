use std::time::Duration;

use tokio::{
    signal::{self},
    time,
};

#[tokio::main]
async fn main() {
    println!("[example-daemon] starting daemon ... ");

    let mut sigterm = signal::unix::signal(signal::unix::SignalKind::terminate())
        .expect("[example-daemon] failed to register SIGTERM handler");

    let mut interval = time::interval(Duration::from_secs(5));

    loop {
        tokio::select! {
            _ = interval.tick() => {
                println!("[example-daemon] daemon is healthy");
            },
            _ = signal::ctrl_c() => {
                println!("[example-daemon] received SIGINT, shutting down daemon ... ");
                break;
            },
            _ = sigterm.recv() => {
                println!("[example-daemon] received SIGTERM, shutting down daemon ... ");
                break;
            }
        }
    }

    println!("[example-daemon] daemon stopped ... ");
}
