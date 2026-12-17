//! The invite a host shares: where to find the host, as a link or a bare code.
//!
//! An invite is 34 bytes: a version byte, one byte naming the host's home relay, and the
//! host's 32-byte endpoint key. They are written as unpadded base64url, which gives 46
//! characters. The invite carries no secret: anyone with it may ask to join, and the host
//! decides who gets a seat.

use std::fmt;

use crate::LinkError;

/// What an invite link starts with, before the code.
pub const INVITE_LINK: &str = "https://playvellum.com/j#";
/// What a link that opens Vellum directly starts with, before the code.
pub const INVITE_SCHEME: &str = "vellum://j/";

/// The version byte of the invites this build writes and reads.
const VERSION: u8 = 1;
const BYTES: usize = 34;
const CHARACTERS: usize = 46;
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Invite {
    /// The index of the host's home relay in the transport's list of relays.
    pub relay: u8,
    /// The host's endpoint key.
    pub key: [u8; 32],
}

impl Invite {
    /// The 46-character code.
    pub fn code(&self) -> String {
        let mut bytes = [0; BYTES];
        bytes[0] = VERSION;
        bytes[1] = self.relay;
        bytes[2..].copy_from_slice(&self.key);
        encode(&bytes)
    }

    /// The link to share, `https://playvellum.com/j#<code>`.
    pub fn link(&self) -> String {
        format!("{INVITE_LINK}{}", self.code())
    }

    /// Read an invite from the link, a `vellum://j/<code>` link or a bare code, ignoring
    /// surrounding whitespace. Anything else, including a code of another version, is refused.
    pub fn parse(text: &str) -> Result<Self, LinkError> {
        let text = text.trim();
        let code = text
            .strip_prefix(INVITE_LINK)
            .or_else(|| text.strip_prefix(INVITE_SCHEME))
            .unwrap_or(text);
        let bytes =
            decode(code).ok_or_else(|| LinkError::Refused("This isn't a Vellum invite.".into()))?;
        if bytes[0] != VERSION {
            return Err(LinkError::Refused(
                "This invite is for another version of Vellum.".into(),
            ));
        }
        let mut key = [0; 32];
        key.copy_from_slice(&bytes[2..]);
        Ok(Self {
            relay: bytes[1],
            key,
        })
    }
}

impl fmt::Display for Invite {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.link())
    }
}

fn encode(bytes: &[u8; BYTES]) -> String {
    let mut code = String::with_capacity(CHARACTERS);
    for chunk in bytes.chunks(3) {
        let mut group = [0; 3];
        group[..chunk.len()].copy_from_slice(chunk);
        let bits = u32::from(group[0]) << 16 | u32::from(group[1]) << 8 | u32::from(group[2]);
        for index in 0..=chunk.len() {
            code.push(char::from(
                ALPHABET[(bits >> (18 - 6 * index) & 63) as usize],
            ));
        }
    }
    code
}

/// The bytes of a code, or `None` unless it is exactly the 46 characters some 34 bytes encode
/// to (so the unused low bits of the last character are zero, and each invite has one code).
fn decode(code: &str) -> Option<[u8; BYTES]> {
    let code = code.as_bytes();
    if code.len() != CHARACTERS {
        return None;
    }
    let mut bytes = [0; BYTES];
    let mut written = 0;
    for chunk in code.chunks(4) {
        let mut bits = 0_u32;
        for (index, &character) in chunk.iter().enumerate() {
            let value = ALPHABET.iter().position(|&letter| letter == character)?;
            bits |= (value as u32) << (18 - 6 * index);
        }
        let count = chunk.len() - 1;
        let group = [(bits >> 16) as u8, (bits >> 8) as u8, bits as u8];
        if group[count..].iter().any(|&byte| byte != 0) {
            return None;
        }
        bytes[written..written + count].copy_from_slice(&group[..count]);
        written += count;
    }
    Some(bytes)
}
