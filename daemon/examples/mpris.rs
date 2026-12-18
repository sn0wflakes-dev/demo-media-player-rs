use std::collections::HashMap;

use zbus::{Connection, OwnedVariant, Result, proxy};

#[proxy(
    interface = "org.mpris.MediaPlayer2.Player",
    default_path = "/org/mpris/MediaPlayer2"
)]
trait MprisPlayer {
    fn play_pause(&self) -> Result<()>;
    fn next(&self) -> Result<()>;
    fn prev(&self) -> Result<()>;

    #[zbus(property)]
    fn playback_status(&self) -> Result<String>;
    #[zbus(property)]
    fn metadata(&self) -> Result<HashMap<String, OwnedVariant>>;
}

#[tokio::main]
async fn main() -> Result<()> {
    let conn = Connection::session().await?;

    let proxy = MprisPlayerProxy::builder(&conn)
        .destination("org.mpris.MediaPlayer2.sonora")
        .build()
        .await?;

    let status = proxy.playback_status().await?;
    let metadata = proxy.metadata().await?;

    println!("Status: {status}, Raw Metadata: {metadata:?}");

    Ok(())
}
