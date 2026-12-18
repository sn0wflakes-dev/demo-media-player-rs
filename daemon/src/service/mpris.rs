use std::{collections::HashMap, sync::Arc};

use protocol::{Button, MPlayer};
use tokio::sync::broadcast::{Receiver, error::RecvError};
use zbus::{OwnedVariant, Result, proxy};

use crate::core::event::Event;
use tracing::error;

#[proxy(
    interface = "org.mpris.MediaPlayer2.Player",
    default_path = "/org/mpris/MediaPlayer2"
)]
pub trait MprisPlayer {
    fn play_pause(&self) -> Result<()>;
    fn next(&self) -> Result<()>;
    fn previous(&self) -> Result<()>;

    #[zbus(property)]
    fn playback_status(&self) -> Result<String>;
    #[zbus(property)]
    fn metadata(&self) -> Result<HashMap<String, OwnedVariant>>;
}

pub async fn command_service(mut rx: Receiver<Arc<Event>>, proxy: MprisPlayerProxy<'static>) {
    loop {
        match rx.recv().await {
            Ok(event) => {
                if let Event::Player(MPlayer { button }) = event.as_ref() {
                    let _ = match button {
                        Button::Play => proxy.play_pause().await,
                        Button::Prev => proxy.previous().await,
                        Button::Next => proxy.next().await,
                    };
                }
            }
            Err(RecvError::Lagged(n)) => {
                error!("[mpris] lagged {n}")
            }
            Err(RecvError::Closed) => break,
        }
    }
}
