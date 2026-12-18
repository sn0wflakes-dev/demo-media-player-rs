use thiserror::Error;

pub mod codec;
pub mod messages;
pub mod packet;

pub const HEADER_LEN: usize = 4;
pub const MAX_LINE_LEN: usize = 64 * 1024;

pub use codec::PacketCodec;
pub use messages::{Button, MMetadata, MPlayer};
pub use packet::{Body, Packet};

#[derive(Debug, Error)]
pub enum CodecError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("invalid JSON format: {0}")]
    InvalidPayloadFormat(#[from] serde_json::error::Error),

    #[error("content can't more than {MAX_LINE_LEN} byte")]
    PayloadTooLong(),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::PacketCodec;
    use crate::messages::{Button, MMetadata, MPlayer};
    use crate::packet::{Body, Packet};
    use tokio_util::bytes::{BufMut, BytesMut};
    use tokio_util::codec::{Decoder, Encoder};

    fn sample_player_packet() -> Packet {
        Packet::new(
            "req-1".to_string(),
            Body::MPlayer(MPlayer {
                button: Button::Play,
            }),
        )
    }

    fn sample_metadata_packet() -> Packet {
        Packet::new(
            "req-2".to_string(),
            Body::MMetadata(MMetadata {
                artwork_path: Some("/tmp/art.png".to_string()),
                song_name: Some("Bohemian Rhapsody".to_string()),
                artist: Some(vec!["Queen".to_string()]),
                album: Some("A Night at the Opera".to_string()),
            }),
        )
    }

    #[test]
    fn test_encode_decode_roundtrip() {
        let mut codec = PacketCodec;
        let mut buf = BytesMut::new();
        let original = sample_metadata_packet();

        // Encode
        codec
            .encode(original.clone(), &mut buf)
            .expect("encoding failed");

        // Verify 4-byte header matches remaining payload length
        let declared_len = u32::from_be_bytes(buf[..HEADER_LEN].try_into().unwrap()) as usize;
        assert_eq!(declared_len, buf.len() - HEADER_LEN);

        // Decode
        let decoded = codec
            .decode(&mut buf)
            .expect("decoding failed")
            .expect("expected a complete frame");

        assert_eq!(original, decoded);
        assert!(buf.is_empty(), "buffer should be completely consumed");
    }

    #[test]
    fn test_decode_partial_header_and_payload() {
        let mut codec = PacketCodec;
        let mut full_buf = BytesMut::new();
        let original = sample_player_packet();
        codec.encode(original.clone(), &mut full_buf).unwrap();

        let mut stream_buf = BytesMut::new();

        // 1. Feed only 2 bytes (incomplete header) -> should return Ok(None)
        stream_buf.extend_from_slice(&full_buf[..2]);
        assert!(codec.decode(&mut stream_buf).unwrap().is_none());
        assert_eq!(stream_buf.len(), 2, "must not consume partial header");

        // 2. Feed remaining header + 3 bytes of payload -> should return Ok(None)
        stream_buf.extend_from_slice(&full_buf[2..HEADER_LEN + 3]);
        assert!(codec.decode(&mut stream_buf).unwrap().is_none());
        assert_eq!(
            stream_buf.len(),
            HEADER_LEN + 3,
            "must not consume partial frame"
        );

        // 3. Feed the rest of the frame -> should yield Some(Packet)
        stream_buf.extend_from_slice(&full_buf[HEADER_LEN + 3..]);
        let decoded = codec.decode(&mut stream_buf).unwrap().unwrap();
        assert_eq!(original, decoded);
        assert!(stream_buf.is_empty());
    }

    #[test]
    fn test_decode_multiple_frames_in_buffer() {
        let mut codec = PacketCodec;
        let mut buf = BytesMut::new();

        let pkt1 = sample_player_packet();
        let pkt2 = sample_metadata_packet();

        codec.encode(pkt1.clone(), &mut buf).unwrap();
        codec.encode(pkt2.clone(), &mut buf).unwrap();

        assert_eq!(codec.decode(&mut buf).unwrap(), Some(pkt1));
        assert_eq!(codec.decode(&mut buf).unwrap(), Some(pkt2));
        assert_eq!(codec.decode(&mut buf).unwrap(), None);
    }

    #[test]
    fn test_encode_payload_too_long() {
        let mut codec = PacketCodec;
        let mut buf = BytesMut::new();

        // Create a packet larger than MAX_LINE_LEN (64 KB)
        let oversized_packet = Packet::new(
            "x".repeat(MAX_LINE_LEN + 100),
            Body::MPlayer(MPlayer {
                button: Button::Next,
            }),
        );

        let err = codec.encode(oversized_packet, &mut buf).unwrap_err();
        assert!(matches!(err, CodecError::PayloadTooLong()));
    }

    #[test]
    fn test_decode_payload_too_long() {
        let mut codec = PacketCodec;
        let mut buf = BytesMut::new();

        // Write a header claiming a length greater than MAX_LINE_LEN
        let invalid_len = (MAX_LINE_LEN + 1) as u32;
        buf.put_u32(invalid_len);

        let err = codec.decode(&mut buf).unwrap_err();
        assert!(matches!(err, CodecError::PayloadTooLong()));
    }

    #[test]
    fn test_decode_invalid_json() {
        let mut codec = PacketCodec;
        let mut buf = BytesMut::new();

        let bad_json = b"{ not valid json }";
        buf.put_u32(bad_json.len() as u32);
        buf.extend_from_slice(bad_json);

        let err = codec.decode(&mut buf).unwrap_err();
        assert!(matches!(err, CodecError::InvalidPayloadFormat(_)));
    }
}
