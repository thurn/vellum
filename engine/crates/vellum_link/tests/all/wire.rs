//! The wire: one DEFLATE stream of JSON per frame, within the size limits.

use std::io::Write;

use flate2::{Compression, read::DeflateDecoder, write::DeflateEncoder};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use vellum_link::{
    LinkError, MAX_FRAME_SIZE,
    wire::{decode, encode, encode_frame},
};

/// A message type of the caller's, standing in for a real protocol.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Message {
    Hello { name: String },
    Update(Value),
    Leave,
    Ping { n: u64 },
    Pong { n: u64 },
}

#[test]
fn frames_hold_the_messages_json_compressed() {
    for (message, value) in [
        (
            Message::Hello {
                name: "Mara".into(),
            },
            json!({"hello": {"name": "Mara"}}),
        ),
        (
            Message::Update(json!({"view": {}})),
            json!({"update": {"view": {}}}),
        ),
        (Message::Leave, json!("leave")),
    ] {
        let frame = encode(&message);
        assert_eq!(
            serde_json::from_reader::<_, Value>(DeflateDecoder::new(frame.as_slice())).unwrap(),
            value
        );
        assert_eq!(decode(&frame), Ok(message));
    }
    assert!(decode::<Message>(b"invalid compressed bytes").is_err());
    assert!(matches!(
        decode::<Message>(&encode(&json!({"unknown": 1}))),
        Err(LinkError::Refused(_))
    ));
}

#[test]
fn accepts_only_one_complete_deflate_stream_per_frame() {
    // A nonfinal stored block with the complete JSON for Leave, but no final block.
    let mut frame = b"\x00\x07\x00\xf8\xff\"leave\"".to_vec();
    assert!(matches!(
        decode::<Message>(&frame),
        Err(LinkError::Refused(_))
    ));
    frame.extend_from_slice(b"\x01\x00\x00\xff\xff");
    assert_eq!(decode(&frame), Ok(Message::Leave));
    frame.push(0);
    assert!(matches!(
        decode::<Message>(&frame),
        Err(LinkError::Refused(_))
    ));
}

#[test]
fn refuses_json_that_expands_beyond_the_wire_limit() {
    // A syntactically valid update whose expansion would exceed the JSON limit.
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(b"{\"update\":\"").unwrap();
    for _ in 0..(32 * 1024) {
        encoder.write_all(&[b'x'; 1024]).unwrap();
    }
    encoder.write_all(b"\"}").unwrap();
    let frame = encoder.finish().unwrap();
    assert!(
        matches!(decode::<Message>(&frame), Err(LinkError::Refused(reason)) if reason.contains("32 MiB"))
    );
    let oversized = Message::Update(Value::String("x".repeat(32 * 1024 * 1024)));
    assert!(
        matches!(encode_frame(&oversized), Err(LinkError::Refused(reason)) if reason.contains("32 MiB"))
    );
}

#[test]
fn refuses_an_oversized_frame_before_decompressing() {
    let frame = vec![0; MAX_FRAME_SIZE + 1];
    assert!(
        matches!(decode::<Message>(&frame), Err(LinkError::Refused(reason)) if reason.contains("8 MiB"))
    );
}
