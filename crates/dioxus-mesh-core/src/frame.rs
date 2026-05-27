//! Length-prefixed framing helpers for byte-stream payloads.

use crate::{MeshError, MeshResult};

const HEADER_LEN: usize = 4;

/// Encodes a payload as a single big-endian length-prefixed frame.
///
/// # Panics
///
/// Panics if the payload is larger than `u32::MAX` bytes.
#[must_use]
pub fn encode_frame(payload: &[u8]) -> Vec<u8> {
    let len = u32::try_from(payload.len()).expect("mesh frames cannot exceed u32::MAX bytes");
    let mut frame = Vec::with_capacity(HEADER_LEN + payload.len());
    frame.extend_from_slice(&len.to_be_bytes());
    frame.extend_from_slice(payload);
    frame
}

/// Decodes a single big-endian length-prefixed frame.
///
/// The input must contain exactly one complete frame: a four-byte payload length
/// followed by that many payload bytes.
///
/// # Errors
///
/// Returns [`MeshError::InvalidFrame`] when the input is too short, the declared
/// payload length is not valid for the current platform, or the payload length
/// does not exactly match the remaining bytes.
pub fn decode_frame(input: &[u8]) -> MeshResult<Vec<u8>> {
    if input.len() < HEADER_LEN {
        return Err(MeshError::InvalidFrame);
    }

    let mut header = [0; HEADER_LEN];
    header.copy_from_slice(&input[..HEADER_LEN]);
    let len = u32::from_be_bytes(header);
    let len = usize::try_from(len).map_err(|_| MeshError::InvalidFrame)?;
    let payload = input.get(HEADER_LEN..).ok_or(MeshError::InvalidFrame)?;

    if payload.len() != len {
        return Err(MeshError::InvalidFrame);
    }

    Ok(payload.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_payload() {
        let payload = b"hello nearby peer";
        let frame = encode_frame(payload);

        assert_eq!(decode_frame(&frame).unwrap(), payload);
    }

    #[test]
    fn rejects_truncated_payload() {
        let frame = [0, 0, 0, 8, b'o', b'o', b'p'];

        assert_eq!(decode_frame(&frame), Err(MeshError::InvalidFrame));
    }
}
