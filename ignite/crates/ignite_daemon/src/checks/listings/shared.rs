//! What the listings in memory share, so that each distinct text of them is held once.
//!
//! A listing names what each check reads, and most checks of a family read the same few lists of
//! files: the 364,000 checks of one interface family named 3.5 million input paths in 4,660
//! distinct lists. On December 23, 2026 a tip round held 4 GB. It kept two or three listings of
//! such a family, made at different commits, and each listing, each keyed check and each check
//! of the round had its own copy of every name and path. Now a list is held once for each
//! listing ([`InputLists`]), every keyed check points to its listing's entry, and a listing
//! points to the entries of an older one that are equal ([`Checks::share_entries`]).

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::{Arc, PoisonError};

use ignite_core::ids::CheckName;
use serde::Deserializer;
use serde::de::{SeqAccess, Visitor};

use super::{Checks, Listed};

/// The distinct input lists of the checks read so far.
#[derive(Default)]
pub(in crate::checks) struct InputLists(HashSet<Arc<[String]>>);

impl InputLists {
    /// The list equal to `inputs` that an earlier check brought, or else `inputs` itself.
    pub(in crate::checks) fn share(&mut self, inputs: Arc<[String]>) -> Arc<[String]> {
        if let Some(found) = self.0.get(&inputs) {
            return Arc::clone(found);
        }
        self.0.insert(Arc::clone(&inputs));
        inputs
    }
}

/// Reads a kept listing's checks. Each one's inputs are shared as it is read, so the text of
/// every check's own list is never in memory at once.
pub(super) fn read_checks<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<Arc<Listed>>, D::Error> {
    struct Entries;

    impl<'de> Visitor<'de> for Entries {
        type Value = Vec<Arc<Listed>>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a list of checks")
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut entries: A) -> Result<Self::Value, A::Error> {
            let mut lists = InputLists::default();
            let mut checks = Vec::new();
            while let Some(mut listed) = entries.next_element::<Listed>()? {
                listed.inputs = lists.share(listed.inputs);
                checks.push(Arc::new(listed));
            }
            Ok(checks)
        }
    }

    deserializer.deserialize_seq(Entries)
}

impl Checks {
    /// `checks`, a listing of `family`, with each entry that a listing of the family in memory
    /// also holds replaced by that one. The listings of two commits differ in few entries.
    pub(in crate::checks) fn share_entries(
        &self,
        family: &str,
        mut checks: Vec<Arc<Listed>>,
    ) -> Vec<Arc<Listed>> {
        let older = {
            let memory = self.listings.lock().unwrap_or_else(PoisonError::into_inner);
            memory
                .iter()
                .filter(|(key, _)| key.family == family)
                .map(|(_, kept)| kept)
                .max_by_key(|kept| kept.checks.len())
                .cloned()
        };
        let Some(older) = older else {
            return checks;
        };
        let entries: HashMap<&CheckName, &Arc<Listed>> =
            older.checks.iter().map(|c| (&c.check, c)).collect();
        for check in &mut checks {
            if let Some(&same) = entries.get(&check.check)
                && same == check
            {
                *check = Arc::clone(same);
            }
        }
        checks
    }
}

#[cfg(test)]
mod tests {
    use super::super::Kept;
    use super::*;
    use crate::checks::tests::tip_test_runner;
    use ignite_core::ids::InputHash;
    use ignite_core::protocol::hub::ListingKey;

    fn listing(checks: &str) -> String {
        format!(r#"{{"sources":"{}","checks":[{checks}]}}"#, "a".repeat(64))
    }

    fn key(hash: char) -> ListingKey {
        ListingKey {
            family: "unit".to_owned(),
            hash: InputHash::new(hash.to_string().repeat(64)).unwrap(),
        }
    }

    #[test]
    fn checks_that_read_the_same_files_share_one_list_and_are_written_as_they_were_read() {
        let text = listing(
            r#"{"check":"unit:a","inputs":["x","y"]},{"check":"unit:b","inputs":["x","y"]},{"check":"unit:c"}"#,
        );
        let kept: Kept = serde_json::from_str(&text).unwrap();
        assert!(Arc::ptr_eq(&kept.checks[0].inputs, &kept.checks[1].inputs));
        assert!(kept.checks[2].inputs.is_empty());
        assert_eq!(serde_json::to_string(&kept).unwrap(), text);
    }

    #[test]
    fn a_second_listing_shares_the_entries_that_did_not_change() {
        let (_, checks) = tip_test_runner();
        let entries = |digest: &str| {
            listing(&format!(
                r#"{{"check":"unit:same","inputs":["x"],"digest":"d"}},{{"check":"unit:moved","digest":"{digest}"}}"#
            ))
        };
        checks.cache.store_listing(&key('b'), &entries("1"));
        checks.cache.store_listing(&key('c'), &entries("2"));
        let read = |hash| {
            let wanted = HashMap::from([("unit".to_owned(), key(hash).hash)]);
            checks.kept_for(wanted).remove("unit").unwrap().1
        };
        let (first, second) = (read('b'), read('c'));
        assert!(Arc::ptr_eq(&first.checks[0], &second.checks[0]));
        assert_eq!(first.checks[1].digest.as_deref(), Some("1"));
        assert_eq!(second.checks[1].digest.as_deref(), Some("2"));
    }
}
