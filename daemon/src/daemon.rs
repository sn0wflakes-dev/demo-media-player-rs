use std::{fs::remove_file, path::Path, sync::Arc};

use futures::StreamExt;
use protocol::{CodecError, PacketCodec};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    net::UnixListener,
};
use tokio_util::codec::Framed;

use crate::core::{event::Event, observer::EventBus};
use tracing::{error, info, warn};

pub async fn run(sock_path: &Path, bus: Arc<EventBus>) -> std::io::Result<()> {
    if sock_path.exists() {
        remove_file(sock_path)?;
    }

    let listener = UnixListener::bind(sock_path)?;
    info!("[daemon] server listen on socket {}", sock_path.display());

    loop {
        match listener.accept().await {
            Ok((stream, _addr)) => {
                let bus = bus.clone();
                tokio::spawn(async move {
                    if let Err(err) = hclient(stream, bus).await {
                        error!("[daemon] client error : {err}");
                    }
                });
            }
            Err(err) => {
                error!("[daemon] error : {err}");
            }
        }
    }
}

pub async fn hclient<S>(stream: S, bus: Arc<EventBus>) -> Result<(), CodecError>
where
    S: AsyncWrite + AsyncRead + Unpin,
{
    let mut frame = Framed::new(stream, PacketCodec::default());

    loop {
        tokio::select! {
            result = frame.next() => {
                match result {
                    Some(Ok(packet)) => {
                        bus.publish(Event::from_packet(packet));
                    }
                    Some(Err(err)) => {
                        return Err(err);
                    }
                    None => {
                        warn!("client disconnected");
                        break;
                    }
                }
            }
        }
    }

    Ok(())
}
