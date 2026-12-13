//! Keeping the music playing while the app updates itself. The host closes the old version of
//! the library before it loads the new one, and the new one takes about a second to load,
//! start and draw. If the old version's music stopped when its client closed, the player would
//! hear that second as silence.
//!
//! So when the old version has handed its music over (`Audio::hand_over`, called as it writes
//! the handoff), its audio thread outlives the client: closing the client leaves the thread
//! playing on. The handoff names a function of the old library, [`release`], with the process
//! it runs in and a token. Just before the new version starts its first track, it calls that
//! function (`Release::call`), and the old thread stops at once, so the two versions' music
//! never sounds together for more than a few milliseconds. If no call comes, because the new
//! version plays no music or is older than this mechanism, the old thread fades out after
//! [`LIMIT`] and ends.
//!
//! The function's address is valid for the whole process, because the host never unloads a
//! library. Its type, `extern "C" fn(u64)`, must never change, since versions built years apart
//! call each other's.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::{Audio, Message, Position, Thread};

/// The longest the music of a closed client plays on when no newer version releases it.
pub(super) const LIMIT: Duration = Duration::from_secs(10);

/// How often a lingering audio thread looks for its release.
pub(super) const POLL: Duration = Duration::from_millis(5);

/// The highest token a newer version has released.
static RELEASED: AtomicU64 = AtomicU64::new(0);
/// The last token handed over.
static ISSUED: AtomicU64 = AtomicU64::new(0);

/// Stops the music this library's closed client handed over with `token`, and every earlier
/// one. A newer version of the library calls it through the address in the handoff.
extern "C" fn release(token: u64) {
    RELEASED.fetch_max(token, Ordering::SeqCst);
}

/// Whether the music handed over with `token` has been released.
pub(super) fn released(token: u64) -> bool {
    RELEASED.load(Ordering::SeqCst) >= token
}

/// How a newer version of the library stops this one's music: the process, the address of
/// [`release`] and the token to pass it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Release {
    pid: u32,
    function: u64,
    token: u64,
}

impl Release {
    /// A new token for the music being handed over now.
    pub(super) fn issue() -> Self {
        let function: extern "C" fn(u64) = release;
        Self {
            pid: std::process::id(),
            function: function as usize as u64,
            token: ISSUED.fetch_add(1, Ordering::SeqCst) + 1,
        }
    }

    pub(super) fn token(self) -> u64 {
        self.token
    }

    /// The release as the handoff writes it, under the music's `"release"`.
    pub(super) fn to_json(self) -> Value {
        json!({"pid": self.pid, "function": self.function, "token": self.token})
    }

    /// The release a handoff's music names, if it names one.
    pub(super) fn read(music: &Value) -> Option<Self> {
        let release = music.get("release")?;
        Some(Self {
            pid: u32::try_from(release.get("pid")?.as_u64()?).ok()?,
            function: release.get("function")?.as_u64()?,
            token: release.get("token")?.as_u64()?,
        })
    }

    /// Stops the previous version's music, if that version runs in this process.
    #[allow(unsafe_code)]
    pub(super) fn call(self) {
        if self.pid != std::process::id() || self.function == 0 {
            return;
        }
        let Ok(address) = usize::try_from(self.function) else {
            return;
        };
        // SAFETY: the handoff comes from the host, which passes it in memory from the previous
        // version of the library in this process (the process id rules out a handoff another
        // process wrote). That version wrote the address of its `release`, whose type is fixed,
        // and the host never unloads a library, so the function is still there.
        let function = unsafe { std::mem::transmute::<usize, extern "C" fn(u64)>(address) };
        function(self.token);
    }
}

impl Audio {
    /// Where the music is, for the handoff to the next version of the library, and how that
    /// version stops this one's music, which from now on plays on after this is dropped.
    pub fn hand_over(&mut self) -> Option<(Position, Release)> {
        let position = self.position()?;
        let release = Release::issue();
        self.handed = Some(release.token());
        Some((position, release))
    }
}

impl Drop for Audio {
    /// Stops the thread, or after a handoff leaves it playing until released.
    fn drop(&mut self) {
        match self.handed {
            Some(token) => {
                self.send(Message::Linger(token));
                drop(self.thread.take());
            }
            None => {
                self.join();
            }
        }
    }
}

impl Thread {
    /// The closed client handed its music over with `token`: it plays on until released, or
    /// for [`LIMIT`].
    pub(super) fn linger(&mut self, token: u64) {
        self.lingering = Some((token, Instant::now() + LIMIT));
    }

    /// How long to wait for a message before moving the music on: a lingering thread looks
    /// for its release more often.
    pub(super) fn wait(&self) -> Duration {
        if self.lingering.is_some() {
            POLL
        } else {
            super::POLL
        }
    }

    /// Stops the previous version's music, if it plays on: this version's music starts now,
    /// or none will.
    pub(super) fn release_previous(&mut self) {
        if let Some(release) = self.release.take() {
            release.call();
        }
    }

    /// Whether a closed client's music is done: released by the next version, or faded out
    /// once [`LIMIT`] has passed.
    pub(super) fn linger_over(&mut self) -> bool {
        let Some((token, until)) = self.lingering else {
            return false;
        };
        if released(token) {
            return true;
        }
        if Instant::now() < until {
            return false;
        }
        self.fade_out();
        self.poll();
        self.fading.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_release_read_back_from_its_json_stops_its_token_and_none_later() {
        let first = Release::issue();
        let second = Release::issue();
        let read = Release::read(&json!({"release": first.to_json()})).unwrap();
        assert_eq!(read, first);
        read.call();
        assert!(released(first.token()));
        assert!(!released(second.token()));
        // Another process's release is never called.
        Release { pid: 0, ..second }.call();
        assert!(!released(second.token()));
    }
}
