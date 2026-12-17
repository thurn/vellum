//! Frames of JSON compressed with DEFLATE, for any message type the caller defines.
//!
//! A frame is one complete raw DEFLATE stream of one JSON value. Decoding bounds both the
//! compressed frame ([`crate::MAX_FRAME_SIZE`]) and the JSON it expands to
//! ([`MAX_JSON_SIZE`]), so a peer cannot make the receiver allocate without limit.

use std::io::Write;

use flate2::{Compression, Decompress, FlushDecompress, Status, write::DeflateEncoder};
use serde::{Serialize, de::DeserializeOwned};

use crate::LinkError;

/// The largest JSON a frame may expand to. Whole views usually compress well, so this bound is
/// separate from, and larger than, the compressed frame's.
pub const MAX_JSON_SIZE: usize = 32 * 1024 * 1024;

/// Compress `message` without checking its size. Tests use it to build frames; a sender uses
/// [`encode_frame`].
pub fn encode<M: Serialize>(message: &M) -> Vec<u8> {
    compress(&json(message))
}

/// Compress `message`, refusing one whose JSON or frame is over the limits.
pub fn encode_frame<M: Serialize>(message: &M) -> Result<Vec<u8>, LinkError> {
    let json = json(message);
    check_json_size(json.len())?;
    let frame = compress(&json);
    crate::frame_length(frame.len())?;
    Ok(frame)
}

fn json<M: Serialize>(message: &M) -> Vec<u8> {
    serde_json::to_vec(message).expect("serialize wire message to memory")
}

fn compress(json: &[u8]) -> Vec<u8> {
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::fast());
    encoder
        .write_all(json)
        .expect("compress wire message to memory");
    encoder.finish().expect("finish wire message in memory")
}

fn check_json_size(len: usize) -> Result<(), LinkError> {
    if len > MAX_JSON_SIZE {
        Err(LinkError::Refused(
            "The JSON message exceeds 32 MiB.".into(),
        ))
    } else {
        Ok(())
    }
}

/// Read one message from a frame: exactly one complete DEFLATE stream holding JSON of `M`.
pub fn decode<M: DeserializeOwned>(frame: &[u8]) -> Result<M, LinkError> {
    crate::frame_length(frame.len())?;
    let mut json = Vec::with_capacity(frame.len().max(1));
    let mut decoder = Decompress::new(false);
    let mut consumed = 0;
    loop {
        let before = json.len();
        let status = decoder
            .decompress_vec(&frame[consumed..], &mut json, FlushDecompress::None)
            .map_err(|error| LinkError::Refused(format!("Invalid compressed message: {error}")))?;
        check_json_size(json.len())?;
        let next = decoder.total_in() as usize;
        if status == Status::StreamEnd && next == frame.len() {
            break;
        }
        if status == Status::StreamEnd || (next == consumed && json.len() == before) {
            return Err(LinkError::Refused(
                "Invalid compressed message length.".into(),
            ));
        }
        consumed = next;
        if json.len() == json.capacity() {
            let capacity = (2 * json.capacity()).min(MAX_JSON_SIZE + 1);
            json.reserve_exact(capacity - json.len());
        }
    }
    serde_json::from_slice(&json)
        .map_err(|error| LinkError::Refused(format!("Invalid wire message: {error}")))
}
