use futures::{SinkExt, StreamExt};
use protocol::{
    codec::PacketCodec,
    messages::{Button, MPlayer},
    packet::{Body, Packet},
};
use tokio::{
    io::{self, AsyncBufReadExt, BufReader},
    net::UnixStream,
};
use tokio_util::codec::Framed;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Match the socket path used by your daemon
    let socket_path = "/tmp/playr.sock";

    let stream = UnixStream::connect(socket_path).await?;
    println!("Connected to {socket_path}");
    println!("Type: play | next | prev | quit");

    let mut frame = Framed::new(stream, PacketCodec::default());
    let mut stdin = BufReader::new(io::stdin()).lines();
    let mut seq = 1u64;

    loop {
        tokio::select! {
            // Read command from terminal -> send Packet to daemon
            line = stdin.next_line() => {
                let Some(line) = line? else { break; };
                let cmd = line.trim().to_lowercase();

                let button = match cmd.as_str() {
                    "play" => Button::Play,
                    "next" => Button::Next,
                    "prev" => Button::Prev,
                    "quit" | "exit" => break,
                    "" => continue,
                    _ => {
                        println!("Unknown command. Use: play | next | prev | quit");
                        continue;
                    }
                };

                let packet = Packet::new(
                    format!("cli-{seq}"),
                    Body::MPlayer(MPlayer { button }),
                );
                seq += 1;

                frame.send(packet).await?;
                println!("-> sent {cmd}");
            }

            // Receive pushed Packets from daemon (e.g., Metadata updates)
            msg = frame.next() => {
                match msg {
                    Some(Ok(packet)) => println!("<- received: {packet:?}"),
                    Some(Err(err)) => {
                        eprintln!("decode error: {err}");
                        break;
                    }
                    None => {
                        println!("daemon closed connection");
                        break;
                    }
                }
            }
        }
    }

    Ok(())
}
