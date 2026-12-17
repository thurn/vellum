//! `vellum://j/<code>` links that the operating system hands to the desktop app, and the queue
//! that carries them to the window.
//!
//! A link arrives on a thread other than the window's: as a launch argument (Windows and Linux),
//! as a `kAEGetURL` Apple event (macOS, `macos_invite.rs`), or, on Windows when Vellum was
//! already running, over a named pipe from the second process that the link started
//! (`windows_pipe`). Each is added to the queue with `push`, and the window loop takes the queue
//! with `take` and tells the library with `vellum_client_invite`.

use std::sync::{Mutex, OnceLock};

/// The scheme every platform registers.
pub const SCHEME: &str = "vellum://";

/// The most bytes of a link the host accepts. A real link is a scheme and a short code, so
/// anything longer is not one.
pub const MAX_LINK: usize = 2048;

static QUEUE: Mutex<Vec<String>> = Mutex::new(Vec::new());
static WAKER: OnceLock<Box<dyn Fn() + Send + Sync>> = OnceLock::new();

/// Sets what `push` calls to make the window loop look at the queue. The first call wins.
pub fn set_waker(waker: impl Fn() + Send + Sync + 'static) {
    let _ = WAKER.set(Box::new(waker));
}

/// Whether `text` is a link of this app's scheme and of a size a link has.
pub fn is_link(text: &str) -> bool {
    text.len() <= MAX_LINK
        && text
            .get(..SCHEME.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(SCHEME))
        && !text.chars().any(char::is_control)
}

/// Adds `link` to the queue and wakes the window loop. Anything that is not a link is dropped,
/// because the sender is another process.
pub fn push(link: &str) {
    let link = link.trim();
    if !is_link(link) {
        eprintln!("vellum: ignored a link that is not a vellum:// link");
        return;
    }
    if let Ok(mut queue) = QUEUE.lock() {
        queue.push(link.to_owned());
    }
    if let Some(waker) = WAKER.get() {
        waker();
    }
}

/// The links pushed since the last call, oldest first.
pub fn take() -> Vec<String> {
    QUEUE
        .lock()
        .map(|mut queue| std::mem::take(&mut *queue))
        .unwrap_or_default()
}

/// The first launch argument that is a link, and the other arguments.
pub fn split_arguments(
    arguments: impl IntoIterator<Item = String>,
) -> (Option<String>, Vec<String>) {
    let mut link = None;
    let mut rest = Vec::new();
    for argument in arguments {
        if link.is_none() && is_link(&argument) {
            link = Some(argument);
        } else {
            rest.push(argument);
        }
    }
    (link, rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_vellum_links_of_a_sensible_size_are_links() {
        assert!(is_link("vellum://j/abc123"));
        assert!(is_link("VELLUM://j/abc123"));
        assert!(!is_link("https://j/abc123"));
        assert!(!is_link("vellum://j/a\nb"));
        assert!(!is_link(&format!("vellum://j/{}", "a".repeat(MAX_LINK))));
        assert!(!is_link("vell"));
    }

    #[test]
    fn a_launch_link_is_taken_out_of_the_arguments() {
        let (link, rest) = split_arguments(
            ["--recovery", "vellum://j/x", "--channel", "canary"].map(String::from),
        );
        assert_eq!(link.as_deref(), Some("vellum://j/x"));
        assert_eq!(rest, ["--recovery", "--channel", "canary"]);
    }
}
