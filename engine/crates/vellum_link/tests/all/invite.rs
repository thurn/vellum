//! Invites round-trip as a link, a `vellum://` link and a bare code, and refuse anything else.

use vellum_link::{Invite, LinkError};

fn invite() -> Invite {
    let mut key = [0; 32];
    for (index, byte) in key.iter_mut().enumerate() {
        *byte = (index as u8).wrapping_mul(37).wrapping_add(250);
    }
    Invite { relay: 2, key }
}

#[test]
fn an_invite_round_trips_in_every_form() {
    let invite = invite();
    let code = invite.code();
    assert_eq!(code.len(), 46);
    assert!(
        code.bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    );
    assert_eq!(invite.link(), format!("https://playvellum.com/j#{code}"));
    for text in [
        invite.link(),
        format!("vellum://j/{code}"),
        code.clone(),
        format!("  {}\n", invite.link()),
    ] {
        assert_eq!(Invite::parse(&text), Ok(invite), "{text:?}");
    }
    let extremes = [
        Invite {
            relay: 0,
            key: [0; 32],
        },
        Invite {
            relay: 255,
            key: [255; 32],
        },
    ];
    for invite in extremes {
        assert_eq!(Invite::parse(&invite.code()), Ok(invite));
    }
}

#[test]
fn the_code_is_the_version_relay_and_key_in_base64url() {
    // The bytes [1, 0, 0 × 32] in unpadded base64url.
    let invite = Invite {
        relay: 0,
        key: [0; 32],
    };
    assert_eq!(invite.code(), format!("AQA{}", "A".repeat(43)));
}

#[test]
fn malformed_invites_are_refused() {
    let code = invite().code();
    let mut wrong_version = code.clone();
    // The first two characters hold the version byte and the relay's top four bits (zero
    // here), so "Ag" in place of "AQ" makes the version 2.
    wrong_version.replace_range(0..2, "Ag");
    let mut noncanonical = code.clone();
    let last = noncanonical.pop().unwrap();
    // Set a low bit that no 34-byte invite uses.
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let index = alphabet
        .iter()
        .position(|&letter| char::from(letter) == last)
        .unwrap();
    noncanonical.push(char::from(alphabet[index | 1]));
    for text in [
        String::new(),
        code[..45].to_owned(),
        format!("{code}A"),
        format!("{}=", &code[..45]),
        format!("{}+", &code[..45]),
        format!("https://example.com/j#{code}"),
        format!("vellum://x/{code}"),
        wrong_version,
        noncanonical,
    ] {
        assert!(
            matches!(Invite::parse(&text), Err(LinkError::Refused(_))),
            "{text:?}"
        );
    }
}
