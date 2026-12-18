use protocol::{Body, MMetadata, MPlayer, Packet};

#[derive(Debug, Clone)]
pub enum Event {
    Player(MPlayer),
    Metadata(MMetadata),
}

impl Event {
    pub fn from_packet(packet: Packet) -> Event {
        match packet.body {
            Body::MPlayer(player) => Event::Player(player),
            Body::MMetadata(metadata) => Event::Metadata(metadata),
        }
    }
}
