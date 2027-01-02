//! Listings larger than the hub's request body limit, sent as several parts.
//!
//! The listing of a large check family grew past `MAX_BODY_BYTES`, so the hub answered 413 and
//! no other machine could reuse it. The hub stores each listing as opaque text under a family
//! and hash, so the split happens here: a large listing is stored as parts under the family
//! names `<family>#part0`, `<family>#part1` and so on (same hash), and the listing's own key
//! holds a short head naming the part count. Parts are stored before the head, so a head that
//! a lookup finds always has its parts (unless the hub has pruned them).
//!
//! A listing that lacks a part is useless, but each later lookup of it, such as a landing's next
//! pass, downloaded every other part again, up to [`PART_BYTES`] each, only to discard them. So
//! a lookup stops at the first missing part, and the client remembers which one it was and asks
//! for it first the next time. After a complete read, the client can reuse the assembled text
//! if a single digest lookup confirms every part still exists and its text is unchanged.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, PoisonError};

use ignite_core::protocol::hub::{ListingKey, ListingLookup, ListingReply, StoredListing};
use ignite_core::traits::{Error, Result};
use ignite_store::hub::listings::digest;

use super::{HubClient, MAX_BODY_BYTES, decode};

/// The largest text of one part: a quarter of the original 100 MiB body limit, to leave room for
/// JSON escaping of quotes and newlines, which can double a part's size on the wire. It stays
/// fixed while the body limit rises, so that a listing is split the same way on every daemon
/// and no reader has to accept a larger part.
pub(super) const PART_BYTES: usize = 25 * 1024 * 1024;

/// Starts the head that stands for a listing stored in parts. A listing is JSON text, which
/// never begins with this.
const HEAD: &str = "ignite-listing-parts ";

/// The index of the part that each split listing was last found to lack.
pub(super) type MissingParts = Arc<Mutex<HashMap<ListingKey, usize>>>;

/// Keep at most this much assembled text across the client's clones.
const COMPLETE_BYTES: usize = 4 * PART_BYTES;

#[derive(Debug)]
struct Complete {
    text: String,
    digests: Vec<String>,
}

type CompleteEntries = VecDeque<(ListingKey, Arc<Complete>)>;

#[derive(Clone, Default)]
pub(super) struct CompleteListings(Arc<Mutex<CompleteEntries>>);

impl std::fmt::Debug for CompleteListings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CompleteListings").finish_non_exhaustive()
    }
}

impl CompleteListings {
    fn get(&self, key: &ListingKey, count: usize) -> Option<Arc<Complete>> {
        let entries = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        entries
            .iter()
            .find(|(held, complete)| held == key && complete.digests.len() == count)
            .map(|(_, complete)| Arc::clone(complete))
    }

    fn forget(&self, key: &ListingKey) {
        let mut entries = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        entries.retain(|(held, _)| held != key);
    }

    fn remember(&self, key: &ListingKey, text: &str, digests: Vec<String>) {
        if text.is_empty() || text.len() > COMPLETE_BYTES {
            return;
        }
        let mut entries = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        entries.retain(|(held, _)| held != key);
        let kept: usize = entries
            .iter()
            .map(|(_, complete)| complete.text.len())
            .sum();
        let mut total = kept + text.len();
        while total > COMPLETE_BYTES {
            let Some((_, expired)) = entries.pop_front() else {
                break;
            };
            total -= expired.text.len();
        }
        let complete = Complete {
            text: text.to_owned(),
            digests,
        };
        entries.push_back((key.clone(), Arc::new(complete)));
    }
}

fn part_key(key: &ListingKey, index: usize) -> ListingKey {
    ListingKey {
        family: format!("{}#part{index}", key.family),
        hash: key.hash.clone(),
    }
}

/// The number of parts a head names, or `None` for an ordinary listing.
fn parts_in(text: &str) -> Option<usize> {
    text.strip_prefix(HEAD)?.trim().parse().ok()
}

/// Splits `text` into pieces of at most `size` bytes, each ending on a character boundary.
fn split(text: &str, size: usize) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let mut end = size.min(rest.len());
        while !rest.is_char_boundary(end) {
            end -= 1;
        }
        let (part, tail) = rest.split_at(end);
        parts.push(part);
        rest = tail;
    }
    parts
}

/// The first bytes of every zstd frame. JSON never begins with them.
const ZSTD_MAGIC: [u8; 4] = [0x28, 0xb5, 0x2f, 0xfd];

/// Decompresses `bytes` if they begin with a zstd frame, or returns them as they are.
pub(crate) fn unpack_zstd(bytes: Vec<u8>, label: &str) -> Result<Vec<u8>> {
    if bytes.starts_with(&ZSTD_MAGIC) {
        zstd::decode_all(bytes.as_slice()).map_err(|e| Error::Unreachable(format!("{label}: {e}")))
    } else {
        Ok(bytes)
    }
}

impl HubClient {
    /// The listings the hub holds for `keys`, with a listing stored in parts still a head.
    ///
    /// The reply comes compressed from a hub that can do so. On December 30, 2026 one part of the
    /// `oracle` listing was 27 MB of JSON, and it took 42 to 76 seconds to reach another machine
    /// of the fleet. The hub stores the same text in 7 MB.
    pub(crate) fn listings_raw(&self, keys: &[ListingKey]) -> Result<Vec<Option<String>>> {
        let request = ListingLookup {
            keys: keys.to_vec(),
            presence_only: false,
            digests: false,
            zstd: true,
        };
        // The hub sends several separately stored listings in one reply. Give that reply as
        // much room as the hub allows for an upload so the HTTP client's default cap doesn't
        // make all of the requested listings appear missing during tip verification.
        let path = "/listings/lookup";
        let answer = self.post_raw(path, &request, Some(MAX_BODY_BYTES))?;
        let body = unpack_zstd(self.ok(path, answer)?.body, path)?;
        let reply: ListingReply = decode(path, &body)?;
        Ok(reply.listings)
    }

    /// Stores `stored`, in parts of at most `size` bytes if it is larger than that.
    pub(crate) fn store_listing_in_parts(&self, stored: &StoredListing, size: usize) -> Result<()> {
        self.complete_listings.forget(&stored.key);
        if stored.listing.len() <= size {
            let _: serde_json::Value = self.post("/listings/store", stored)?;
            return Ok(());
        }
        let parts = split(&stored.listing, size);
        for (index, part) in parts.iter().enumerate() {
            let piece = StoredListing {
                key: part_key(&stored.key, index),
                listing: (*part).to_owned(),
            };
            let _: serde_json::Value = self.post("/listings/store", &piece)?;
        }
        let head = StoredListing {
            key: stored.key.clone(),
            listing: format!("{HEAD}{}", parts.len()),
        };
        let _: serde_json::Value = self.post("/listings/store", &head)?;
        Ok(())
    }

    /// Replaces each head in `found` by the text of its parts, or by `None` if a part is
    /// missing or cannot be read. The other listings are returned all the same, and the error
    /// is returned only when no listing arrived: until December 30, 2026 a part of `oracle`
    /// that timed out also discarded the 8 KB listing of `client-completion`, which then took
    /// 22 minutes to make again.
    pub(super) fn join_listing_parts(
        &self,
        keys: &[ListingKey],
        found: Vec<Option<String>>,
    ) -> Result<Vec<Option<String>>> {
        let mut joined = Vec::with_capacity(found.len());
        let mut failed = None;
        for (key, text) in keys.iter().zip(found) {
            let Some(count) = text.as_deref().and_then(parts_in) else {
                joined.push(text);
                continue;
            };
            joined.push(self.join_parts(key, count).unwrap_or_else(|error| {
                eprintln!(
                    "ignite: cannot read the kept listing of {} from the hub: {error}",
                    key.family
                );
                failed.get_or_insert(error);
                None
            }));
        }
        match failed {
            Some(error) if joined.iter().all(Option::is_none) => Err(error),
            _ => Ok(joined),
        }
    }

    /// The `count` parts of `key`'s listing as one text, or `None` if the hub lacks one. One
    /// part per request, so a reply stays under the size the client reads.
    fn join_parts(&self, key: &ListingKey, count: usize) -> Result<Option<String>> {
        let part = |index| -> Result<Option<String>> {
            let reply = self.listings_raw(&[part_key(key, index)])?;
            Ok(reply.into_iter().next().flatten())
        };
        let missing = || {
            self.missing_parts
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
        };
        if let Some(complete) = self.complete_listings.get(key, count) {
            let request = ListingLookup {
                keys: (0..count).map(|index| part_key(key, index)).collect(),
                // An older hub will answer with empty strings for present parts. They do
                // not match a digest, so the reader goes back to fetching the part texts.
                presence_only: true,
                digests: true,
                zstd: false,
            };
            let reply: ListingReply = self.post("/listings/lookup", &request)?;
            if reply.listings.len() == count {
                if let Some(index) = reply.listings.iter().position(Option::is_none) {
                    self.complete_listings.forget(key);
                    missing().insert(key.clone(), index);
                    return Ok(None);
                }
                if reply
                    .listings
                    .iter()
                    .map(Option::as_ref)
                    .eq(complete.digests.iter().map(Some))
                {
                    return Ok(Some(complete.text.clone()));
                }
            }
            self.complete_listings.forget(key);
        }
        let lacked = missing().get(key).copied().filter(|&index| index < count);
        let mut read_first = None;
        if let Some(index) = lacked {
            let Some(text) = part(index)? else {
                return Ok(None);
            };
            read_first = Some((index, text));
        }
        let mut whole = String::new();
        let mut digests = Vec::new();
        for index in 0..count {
            let text = match read_first.take_if(|(first, _)| *first == index) {
                Some((_, text)) => Some(text),
                None => part(index)?,
            };
            let Some(text) = text else {
                missing().insert(key.clone(), index);
                return Ok(None);
            };
            if whole.len() + text.len() <= COMPLETE_BYTES {
                digests.push(digest(&text));
            }
            whole.push_str(&text);
        }
        missing().remove(key);
        self.complete_listings.remember(key, &whole, digests);
        Ok(Some(whole))
    }
}
