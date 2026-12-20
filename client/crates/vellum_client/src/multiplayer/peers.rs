//! Past multiplayer peers kept on disk in `<data>/multiplayer/peers.json`.
//!
//! Both hosts and guests record the peers they have played with so that future sessions can
//! discover open rooms from known peers without an out-of-band invite link, and so that hosts
//! answer discovery probes only from peers they have played with before.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

/// The most past peers kept in `peers.json`, ordered newest-first.
pub const MAX_PEERS: usize = 30;

/// Serializes read-modify-write updates to `peers.json` across threads in the same process.
static WRITE_LOCK: Mutex<()> = Mutex::new(());

/// One peer this install has played with before.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Peer {
    #[serde(with = "hex_key")]
    pub key: [u8; 32],
    pub name: String,
    #[serde(default)]
    pub relay: Option<u8>,
    /// When this peer was last seen in a room, in UTC RFC 3339 (`vellum_session::journal::utc`).
    pub last_played: String,
}

/// The list of past peers stored in `<data>/multiplayer/peers.json`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Peers {
    #[serde(default)]
    pub peers: Vec<Peer>,
}

impl Peers {
    /// `<data>/multiplayer/peers.json`.
    #[must_use]
    pub fn path(data: &Path) -> PathBuf {
        data.join("multiplayer").join("peers.json")
    }

    /// Reads `peers.json` from `data`, returning an empty list if the file is missing or cannot
    /// be parsed.
    #[must_use]
    pub fn load(data: &Path) -> Self {
        let Ok(bytes) = std::fs::read(Self::path(data)) else {
            return Self::default();
        };
        serde_json::from_slice(&bytes).unwrap_or_default()
    }

    /// Writes `peers.json` atomically through a partial file and rename.
    pub fn save(&self, data: &Path) -> std::io::Result<()> {
        let path = Self::path(data);
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let partial = path.with_extension("json.partial");
        std::fs::write(&partial, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(partial, path)
    }

    /// Whether `key` is in this peer list.
    #[must_use]
    pub fn contains(&self, key: &[u8; 32]) -> bool {
        self.peers.iter().any(|peer| peer.key == *key)
    }

    /// Inserts or updates the peer with `key`, deduplicating by `key`, preserving an existing
    /// `Some(relay)` when `relay` is `None`, sorting newest-first by `last_played`, and capping
    /// the list at [`MAX_PEERS`].
    pub fn upsert(&mut self, key: [u8; 32], name: &str, relay: Option<u8>, last_played: String) {
        let trimmed = name.trim();
        let previous = self
            .peers
            .iter()
            .position(|peer| peer.key == key)
            .map(|index| self.peers.remove(index));
        let merged_relay = relay.or_else(|| previous.as_ref().and_then(|peer| peer.relay));
        let merged_name = if trimmed.is_empty() {
            previous.map(|peer| peer.name).unwrap_or_default()
        } else {
            trimmed.to_owned()
        };
        // Insert at the front before a stable sort so ties on `last_played` keep the latest
        // update first.
        self.peers.insert(
            0,
            Peer {
                key,
                name: merged_name,
                relay: merged_relay,
                last_played,
            },
        );
        self.peers.sort_by(|a, b| b.last_played.cmp(&a.last_played));
        self.peers.truncate(MAX_PEERS);
    }

    /// Loads `peers.json` from `data`, records `key` with the current UTC timestamp, and saves
    /// it back atomically.
    pub fn record(
        data: &Path,
        key: [u8; 32],
        name: &str,
        relay: Option<u8>,
    ) -> std::io::Result<()> {
        let _guard = WRITE_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let mut peers = Self::load(data);
        let now = vellum_session::journal::utc(SystemTime::now());
        peers.upsert(key, name, relay, now);
        peers.save(data)
    }

    /// Updates the stored relay index for `key` in `peers.json` without changing `last_played`
    /// or the peer's order. Does nothing if `key` is absent or already has `Some(relay)`.
    pub fn set_relay(data: &Path, key: &[u8; 32], relay: u8) -> std::io::Result<()> {
        let _guard = WRITE_LOCK.lock().unwrap_or_else(PoisonError::into_inner);
        let mut peers = Self::load(data);
        let Some(peer) = peers.peers.iter_mut().find(|peer| peer.key == *key) else {
            return Ok(());
        };
        if peer.relay == Some(relay) {
            return Ok(());
        }
        peer.relay = Some(relay);
        peers.save(data)
    }
}

mod hex_key {
    use serde::{Deserializer, Serializer, de};

    pub(super) fn serialize<S: Serializer>(
        key: &[u8; 32],
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let hex = key.iter().fold(String::with_capacity(64), |mut hex, byte| {
            hex.push(char::from_digit(u32::from(byte >> 4), 16).unwrap_or('0'));
            hex.push(char::from_digit(u32::from(byte & 15), 16).unwrap_or('0'));
            hex
        });
        serializer.serialize_str(&hex)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<[u8; 32], D::Error> {
        let hex = <String as serde::Deserialize>::deserialize(deserializer)?;
        let digits = hex.as_bytes();
        if digits.len() != 64 {
            return Err(de::Error::custom("a key has 64 hexadecimal digits"));
        }
        let mut key = [0; 32];
        for (at, byte) in key.iter_mut().enumerate() {
            let pair = std::str::from_utf8(&digits[2 * at..2 * at + 2]).unwrap_or("");
            *byte = u8::from_str_radix(pair, 16)
                .map_err(|_| de::Error::custom("a key has 64 hexadecimal digits"))?;
        }
        Ok(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(byte: u8) -> [u8; 32] {
        [byte; 32]
    }

    #[test]
    fn persists_deduplicates_and_preserves_known_relay() {
        let dir = tempfile::tempdir().unwrap();
        let mut peers = Peers::default();
        peers.upsert(key(1), "Ari", Some(2), "2026-01-01T00:00:01Z".into());
        peers.upsert(key(2), "Bo", None, "2026-01-01T00:00:02Z".into());
        // Updating peer 1 with `relay: None` preserves `Some(2)` and moves it to the front.
        peers.upsert(key(1), "Ari2", None, "2026-01-01T00:00:03Z".into());
        peers.save(dir.path()).unwrap();

        let loaded = Peers::load(dir.path());
        assert_eq!(loaded.peers.len(), 2);
        assert_eq!(loaded.peers[0].key, key(1));
        assert_eq!(loaded.peers[0].name, "Ari2");
        assert_eq!(loaded.peers[0].relay, Some(2));
        assert_eq!(loaded.peers[1].key, key(2));
        assert_eq!(loaded.peers[1].relay, None);

        // A new explicit relay replaces the saved one.
        let mut loaded = loaded;
        loaded.upsert(key(1), "Ari2", Some(3), "2026-01-01T00:00:04Z".into());
        assert_eq!(loaded.peers[0].relay, Some(3));
    }

    #[test]
    fn caps_at_max_peers_keeping_newest_first() {
        let mut peers = Peers::default();
        for i in 0..35u8 {
            peers.upsert(
                key(i),
                &format!("P{i}"),
                Some(i % 4),
                format!("2026-01-01T00:00:{i:02}Z"),
            );
        }
        assert_eq!(peers.peers.len(), MAX_PEERS);
        assert_eq!(peers.peers[0].key, key(34));
        assert_eq!(peers.peers[MAX_PEERS - 1].key, key(5));
        assert!(!peers.contains(&key(0)));
        assert!(peers.contains(&key(34)));
    }
}
