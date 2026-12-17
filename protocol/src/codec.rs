use tokio_util::{
    bytes::{Buf, BufMut},
    codec::{Decoder, Encoder},
};

use crate::{CodecError, HEADER_LEN, MAX_LINE_LEN, packet::Packet};

#[derive(Debug, Default)]
pub struct PacketCodec;

/// Here are an custom Decoder for length-prefixed framming
// The primary target are also can be solved with method from tokio_util
// using LengthDelimitedCodec
// Reason of why i build this, is because
// i wanna learn method in framing messages
impl Decoder for PacketCodec {
    type Item = Packet;
    type Error = CodecError;

    fn decode(
        &mut self,
        src: &mut tokio_util::bytes::BytesMut,
    ) -> Result<Option<Self::Item>, Self::Error> {
        if src.len() < HEADER_LEN {
            return Ok(None);
        }

        let length = u32::from_be_bytes(
            src[..HEADER_LEN]
                .try_into()
                .expect("playload header checked"),
        ) as usize;

        if length > MAX_LINE_LEN {
            return Err(CodecError::PayloadTooLong());
        }

        let frame_len = HEADER_LEN + length;

        if src.len() < frame_len {
            return Ok(None);
        }

        src.advance(HEADER_LEN);
        let payload = src.split_to(length);
        let packet = serde_json::from_slice(&payload)?;

        Ok(Some(packet))
    }
}

/// Here are an custom Encoder for length-prefixed framming
impl Encoder<Packet> for PacketCodec {
    type Error = CodecError;

    fn encode(
        &mut self,
        item: Packet,
        dst: &mut tokio_util::bytes::BytesMut,
    ) -> Result<(), Self::Error> {
        let payload = serde_json::to_vec(&item)?;

        if payload.len() > MAX_LINE_LEN {
            return Err(CodecError::PayloadTooLong());
        }

        let length = u32::try_from(payload.len()).map_err(|_| CodecError::PayloadTooLong())?;

        dst.reserve(HEADER_LEN + payload.len());
        dst.put_u32(length);
        dst.extend_from_slice(&payload);

        Ok(())
    }
}
