//! A verifier's train evidence sent in bounded parts.
//!
//! One platform's evidence names every check a generation requires, over 300,000 keys on macOS,
//! which is tens of megabytes of JSON. On December 17 the connection carrying one such post
//! broke ("io: Broken pipe"), the hub kept nothing, and the next round listed and posted
//! everything again. Evidence larger than [`PART_BYTES`] is now cut into parts that the hub
//! stores one at a time, so a dropped connection costs one part, and the hub handles the
//! evidence only once it holds every part.

use serde::{Deserialize, Serialize};

use super::Evidence;
use crate::ids::InputHash;

/// The largest text of one part. Small enough that resending a lost part is cheap, and large
/// enough that ordinary evidence is one request.
pub const PART_BYTES: usize = 4 * 1024 * 1024;

/// What the parts of one upload carry once they are joined: the fields of
/// [`super::Action::Evidence`] besides the lease, which can be renewed between parts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Upload {
    pub evidence: Evidence,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub relisted: bool,
}

/// One part of an [`Upload`]'s JSON text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    /// The SHA-256 of the whole text, which names the upload. A retry of the same evidence has
    /// the same name, so the hub keeps the parts it already holds.
    pub upload: InputHash,
    pub index: u32,
    pub count: u32,
    pub text: String,
}

fn digest(text: &str) -> InputHash {
    use sha2::{Digest, Sha256};
    InputHash::new(format!("{:x}", Sha256::digest(text.as_bytes()))).expect("SHA-256 hex")
}

impl Upload {
    /// The upload's text cut into parts of at most `size` bytes, each ending on a character
    /// boundary. Evidence that fits in one part is still one part.
    pub fn parts(&self, size: usize) -> Vec<Part> {
        let text = serde_json::to_string(self).expect("train evidence serializes as JSON");
        let upload = digest(&text);
        let mut pieces = Vec::new();
        let mut rest = text.as_str();
        while !rest.is_empty() {
            let mut end = size.max(4).min(rest.len());
            while !rest.is_char_boundary(end) {
                end -= 1;
            }
            let (piece, tail) = rest.split_at(end);
            pieces.push(piece.to_owned());
            rest = tail;
        }
        let count = u32::try_from(pieces.len()).expect("fewer than 2^32 parts");
        pieces
            .into_iter()
            .zip(0..)
            .map(|(text, index)| Part {
                upload: upload.clone(),
                index,
                count,
                text,
            })
            .collect()
    }

    /// Joins `parts`, which must be every part of one upload in order, and checks the text
    /// against the upload's name.
    pub fn join(parts: &[Part]) -> Result<Self, String> {
        let Some(first) = parts.first() else {
            return Err("an evidence upload has no parts".into());
        };
        if parts.len() != first.count as usize
            || parts.iter().zip(0..).any(|(part, index)| {
                part.index != index || part.count != first.count || part.upload != first.upload
            })
        {
            return Err("an evidence upload's parts do not fit together".into());
        }
        let text: String = parts.iter().map(|p| p.text.as_str()).collect();
        if digest(&text) != first.upload {
            return Err("an evidence upload's parts do not match its hash".into());
        }
        serde_json::from_str(&text).map_err(|e| format!("an evidence upload is malformed: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Os;
    use crate::protocol::hub::ResultKey;
    use crate::tipround::shared::train::{Pin, TrainId};

    fn upload(keys: usize) -> Upload {
        let required: Vec<_> = (0..keys)
            .map(|i| ResultKey {
                check: format!("unit:check{i}").parse().unwrap(),
                hash: "ab".repeat(32).parse().unwrap(),
                platform: Some(Os::Linux),
            })
            .collect();
        Upload {
            evidence: Evidence {
                pin: Pin {
                    train: TrainId(4),
                    generation: 8,
                    head: "a".repeat(40).parse().unwrap(),
                },
                platform: Os::Linux,
                policy_hash: "cd".repeat(32).parse().unwrap(),
                listing_complete: true,
                passed: required.clone(),
                required,
                failed: vec![],
                dropped_witnesses: vec![],
                deferred: vec![],
                incomplete: vec![],
                failed_listings: vec![],
                listing_failures: std::collections::BTreeMap::new(),
            },
            relisted: true,
        }
    }

    #[test]
    fn parts_join_back_into_the_same_evidence_and_refuse_a_gap() {
        let whole = upload(200);
        let parts = whole.parts(1000);
        assert!(parts.len() > 10, "{}", parts.len());
        assert!(parts.iter().all(|p| p.text.len() <= 1000));
        assert_eq!(Upload::join(&parts).unwrap(), whole);
        // The same evidence always has the same name, so a retry finds its earlier parts.
        assert_eq!(whole.parts(1000)[0].upload, parts[0].upload);
        let mut gap = parts.clone();
        gap.remove(3);
        assert!(Upload::join(&gap).is_err());
        let mut altered = parts;
        altered[2].text.push(' ');
        assert!(Upload::join(&altered).is_err());
        assert_eq!(upload(1).parts(PART_BYTES).len(), 1);
    }
}
