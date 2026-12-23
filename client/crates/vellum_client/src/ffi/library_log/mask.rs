//! Takes keys, IP addresses and invites out of a library's message before it is written.

use std::net::{Ipv4Addr, Ipv6Addr};

use vellum_link::{INVITE_LINK, INVITE_SCHEME, Invite};

/// The fewest hex digits in a row that may be a key.
const KEY_DIGITS: usize = 32;

/// `text` with each invite, IP address and run of [`KEY_DIGITS`] or more hex digits replaced by
/// `<invite>`, `<ip>` and `<key>`. A port stays.
pub(crate) fn mask(text: &str) -> String {
    let text = replace_runs(text, code_byte, |run| {
        Invite::parse(run).ok().map(|_| "<invite>".to_owned())
    });
    // A link whose code does not parse, such as one cut short, goes too.
    let text = after_prefix(&after_prefix(&text, INVITE_LINK), INVITE_SCHEME);
    let text = replace_runs(&text, address_byte, ipv6);
    let text = replace_runs(&text, |b| b.is_ascii_digit() || b == b'.', ipv4);
    replace_runs(
        &text,
        |b| b.is_ascii_hexdigit(),
        |run| (run.len() >= KEY_DIGITS).then(|| "<key>".to_owned()),
    )
}

/// `text` with each longest run of bytes `part` accepts, all of them ASCII, replaced by what
/// `with` gives for it, if anything.
fn replace_runs(
    text: &str,
    part: impl Fn(u8) -> bool,
    with: impl Fn(&str) -> Option<String>,
) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.bytes().position(&part) {
        let length = rest.as_bytes()[start..]
            .iter()
            .position(|&b| !part(b))
            .unwrap_or(rest.len() - start);
        let run = &rest[start..start + length];
        out.push_str(&rest[..start]);
        match with(run) {
            Some(replacement) => out.push_str(&replacement),
            None => out.push_str(run),
        }
        rest = &rest[start + length..];
    }
    out.push_str(rest);
    out
}

/// Whether `b` can be part of an invite's code.
fn code_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'-' || b == b'_'
}

/// Whether `b` can be part of an IPv6 address or of a word touching one.
fn address_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b':' || b == b'.'
}

/// `text` with any code that follows `prefix` replaced by `<invite>`.
fn after_prefix(text: &str, prefix: &str) -> String {
    let mut parts = text.split(prefix);
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        out.push_str(prefix);
        let code = part
            .bytes()
            .position(|b| !code_byte(b))
            .unwrap_or(part.len());
        if code > 0 {
            out.push_str("<invite>");
        }
        out.push_str(&part[code..]);
    }
    out
}

/// A run that is an IPv6 address, perhaps after a label such as `addr:` and before a full stop
/// or a colon. It needs a digit, so that a Rust path such as `add::bad` is left alone.
fn ipv6(run: &str) -> Option<String> {
    let mut label = 0;
    while let Some(colon) = run[label..].find(':') {
        if run[label..label + colon]
            .bytes()
            .all(|b| b.is_ascii_hexdigit())
        {
            break;
        }
        label += colon + 1;
    }
    let mut address = run[label..].trim_end_matches('.');
    if !address.ends_with("::") {
        address = address.strip_suffix(':').unwrap_or(address);
    }
    address.bytes().find(u8::is_ascii_digit)?;
    address.parse::<Ipv6Addr>().ok()?;
    let end = label + address.len();
    Some(format!("{}<ip>{}", &run[..label], &run[end..]))
}

/// A run of digits and dots that is an IPv4 address, perhaps before a full stop.
fn ipv4(run: &str) -> Option<String> {
    let address = run.trim_end_matches('.');
    address.parse::<Ipv4Addr>().ok()?;
    Some(format!("<ip>{}", &run[address.len()..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_addresses_and_invites_are_masked() {
        let key = "0123456789abcdef".repeat(4);
        let invite = Invite {
            relay: 0,
            key: [7; 32],
        };
        for (said, written) in [
            (format!("endpoint {key}."), "endpoint <key>.".to_owned()),
            (format!("PublicKey({key})"), "PublicKey(<key>)".to_owned()),
            (
                format!("join {} or {}", invite.link(), invite.code()),
                format!("join {INVITE_LINK}<invite> or <invite>"),
            ),
            (
                format!("open {INVITE_SCHEME}AQAHBw"),
                format!("open {INVITE_SCHEME}<invite>"),
            ),
            (
                "from 192.168.1.20:4433.".to_owned(),
                "from <ip>:4433.".to_owned(),
            ),
            (
                "to [2001:db8::1]:443".to_owned(),
                "to [<ip>]:443".to_owned(),
            ),
            ("addr:fe80::1%en0".to_owned(), "addr:<ip>%en0".to_owned()),
            (
                "peer ::1: closed".to_owned(),
                "peer <ip>: closed".to_owned(),
            ),
            ("at ::ffff:10.0.0.1.".to_owned(), "at <ip>.".to_owned()),
        ] {
            assert_eq!(mask(&said), written, "{said}");
        }
    }

    #[test]
    fn ordinary_words_times_and_paths_are_kept() {
        for text in [
            "iroh::socket::transports: retry in 1.5s",
            "Device::create_buffer failed at 12:30:45",
            "wgpu 29.0.1, id abcdef0123",
        ] {
            assert_eq!(mask(text), text);
        }
    }
}
