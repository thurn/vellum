use super::*;

#[test]
fn listings_are_looked_up_and_stored_by_family_and_hash() {
    let hub = FakeHttpHub::start(|_, url, _| {
        if url.ends_with("/listings/lookup") {
            (200, r#"{"listings": ["[1]", null]}"#.to_owned())
        } else {
            (200, r#"{"ok": true}"#.to_owned())
        }
    });
    let key = |family: &str| ListingKey {
        family: family.to_owned(),
        hash: ignite_core::ids::InputHash::new("b".repeat(64)).unwrap(),
    };
    let found = hub.client().listings(&[key("unit"), key("rs")]).unwrap();
    assert_eq!(found, [Some("[1]".to_owned()), None]);
    let stored = StoredListing {
        key: key("unit"),
        listing: "[1]".to_owned(),
    };
    hub.client().store_listing(&stored).unwrap();
    let seen = hub.seen();
    assert_eq!(seen[0].url, "/test/api/listings/lookup");
    assert_eq!(seen[1].url, "/test/api/listings/store");
    let sent: StoredListing = serde_json::from_str(&seen[1].body).unwrap();
    assert_eq!(sent, stored);
    assert!(matches!(
        stopped_hub().listings(&[key("unit")]),
        Err(Error::Unreachable(_))
    ));
}

#[test]
fn large_native_listings_are_returned_in_request_order_with_missing_slots() {
    use crate::checks::adapters::Listed;
    use crate::checks::listings::Kept;

    let key = |family: &str| ListingKey {
        family: family.to_owned(),
        hash: ignite_core::ids::InputHash::new("b".repeat(64)).unwrap(),
    };
    let keys = [
        key("native-detail"),
        key("native-missing"),
        key("native-interface"),
    ];
    let listing = |key: &ListingKey| {
        let checks = (0..6000)
            .map(|index| Listed {
                location: None,
                candidate_required: false,
                rule_sample: false,
                check: format!("{}:case-{index}", key.family).parse().unwrap(),
                inputs: (0..16)
                    .map(|part| {
                        format!(
                            "fixtures/{}/scenario_{index}/recording_{part}/expected.json",
                            key.family
                        )
                    })
                    .collect(),
                digest: None,
                package: None,
                target: None,
                refused: None,
            })
            .map(std::sync::Arc::new)
            .collect();
        serde_json::to_string(&Kept {
            sources: key.hash.clone(),
            checks,
            reads: None,
            packages: None,
            digest_inputs: None,
        })
        .unwrap()
    };
    let expected = [Some(listing(&keys[0])), None, Some(listing(&keys[2]))];
    let reply = |listings| serde_json::to_string(&ListingReply { listings }).unwrap();
    let default_limit = 10 * 1024 * 1024;
    for listing in expected.iter().flatten() {
        assert!(reply(vec![Some(listing.clone())]).len() < default_limit);
    }
    let body = reply(expected.to_vec());
    assert!(body.len() > default_limit);

    let hub = FakeHttpHub::start(move |_, _, _| (200, body.clone()));
    let found = hub.client().listings(&keys).unwrap();
    assert!(
        found == expected,
        "the listings and missing slot must match"
    );
    let seen = hub.seen();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].url, "/test/api/listings/lookup");
    let sent: ListingLookup = serde_json::from_str(&seen[0].body).unwrap();
    assert_eq!(sent.keys, keys);
    assert!(!sent.presence_only);
}

#[test]
fn a_listing_over_the_part_size_is_stored_in_parts_and_read_back_whole() {
    use std::collections::HashMap;
    use std::sync::Mutex;

    let held: Mutex<HashMap<String, String>> = Mutex::new(HashMap::new());
    let hub = FakeHttpHub::start(move |_, url, body| {
        let mut held = held.lock().unwrap();
        if url.ends_with("/listings/store") {
            let stored: StoredListing = serde_json::from_str(body).unwrap();
            held.insert(stored.key.family, stored.listing);
            (200, r#"{"ok": true}"#.to_owned())
        } else {
            let lookup: ListingLookup = serde_json::from_str(body).unwrap();
            let listings: Vec<Option<String>> = lookup
                .keys
                .iter()
                .map(|key| held.get(&key.family).cloned())
                .collect();
            (
                200,
                serde_json::to_string(&ListingReply { listings }).unwrap(),
            )
        }
    });
    let key = ListingKey {
        family: "client-interface".to_owned(),
        hash: ignite_core::ids::InputHash::new("c".repeat(64)).unwrap(),
    };
    // Multi-byte characters, so that a part boundary must move to a character boundary.
    let listing = "{\"checks\": [\"é\"]}\n".repeat(50);
    let stored = StoredListing {
        key: key.clone(),
        listing: listing.clone(),
    };
    let client = hub.client();
    client.store_listing_in_parts(&stored, 64).unwrap();
    assert!(hub.seen().len() > 3, "the listing went in several requests");
    assert!(hub.seen().iter().all(|seen| seen.body.len() < 400));
    assert_eq!(client.listings(&[key]).unwrap(), [Some(listing)]);
}

#[test]
fn a_repeated_lookup_of_a_listing_that_lacks_a_part_asks_for_that_part_alone() {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    let held: Arc<Mutex<HashMap<String, String>>> = Arc::default();
    let shared = Arc::clone(&held);
    let hub = FakeHttpHub::start(move |_, url, body| {
        let mut held = shared.lock().unwrap();
        if url.ends_with("/listings/store") {
            let stored: StoredListing = serde_json::from_str(body).unwrap();
            held.insert(stored.key.family, stored.listing);
            (200, r#"{"ok": true}"#.to_owned())
        } else {
            let lookup: ListingLookup = serde_json::from_str(body).unwrap();
            let listings = lookup
                .keys
                .iter()
                .map(|k| {
                    let text = held.get(&k.family)?;
                    Some(if lookup.digests {
                        ignite_store::hub::listings::digest(text)
                    } else {
                        text.clone()
                    })
                })
                .collect();
            (
                200,
                serde_json::to_string(&ListingReply { listings }).unwrap(),
            )
        }
    });
    let key = ListingKey {
        family: "unit".to_owned(),
        hash: ignite_core::ids::InputHash::new("d".repeat(64)).unwrap(),
    };
    let client = hub.client();
    let store = |listing: &str| {
        let stored = StoredListing {
            key: key.clone(),
            listing: listing.to_owned(),
        };
        client.store_listing_in_parts(&stored, 4).unwrap();
    };
    // The requests one lookup sends, and what it finds.
    let look_up = || {
        let before = hub.seen().len();
        let found = client.listings(std::slice::from_ref(&key)).unwrap();
        (hub.seen().len() - before, found)
    };
    store("aaaabbbbccccdddd");
    let pruned = held.lock().unwrap().remove("unit#part2").unwrap();
    // The head, then parts 0 to 2. Part 3 is of no use without part 2.
    assert_eq!(look_up(), (4, vec![None]));
    // The head and the part that was missing.
    assert_eq!(look_up(), (2, vec![None]));

    held.lock().unwrap().insert("unit#part2".to_owned(), pruned);
    let whole = Some("aaaabbbbccccdddd".to_owned());
    assert_eq!(look_up(), (5, vec![whole.clone()]));
    assert_eq!(look_up(), (2, vec![whole]));

    // Another writer replaces a part under the same listing key and part count.
    held.lock()
        .unwrap()
        .insert("unit#part2".to_owned(), "EEEE".to_owned());
    let changed = Some("aaaabbbbEEEEdddd".to_owned());
    assert_eq!(look_up(), (6, vec![changed.clone()]));
    assert_eq!(look_up(), (2, vec![changed.clone()]));

    // Pruning a part of the successful listing now makes it unavailable.
    let pruned = held.lock().unwrap().remove("unit#part0").unwrap();
    assert_eq!(look_up(), (2, vec![None]));
    assert_eq!(look_up(), (2, vec![None]));
    held.lock().unwrap().insert("unit#part0".to_owned(), pruned);
    assert_eq!(look_up(), (5, vec![changed]));
}

fn multipart_hub(
    listing: &'static str,
    digest_status: Arc<std::sync::atomic::AtomicU16>,
    presence_only: Arc<std::sync::atomic::AtomicBool>,
) -> FakeHttpHub {
    use std::sync::atomic::Ordering;

    use ignite_core::protocol::hub::{LookupReply, LookupRequest};

    let chunks = [&listing[..16], &listing[16..32], &listing[32..]];
    FakeHttpHub::start(move |_, url, body| {
        if url.ends_with("/results/lookup") {
            let query: LookupRequest = serde_json::from_str(body).unwrap();
            let reply = LookupReply {
                results: vec![None; query.keys.len()],
            };
            return (200, serde_json::to_string(&reply).unwrap());
        }
        assert!(url.ends_with("/listings/lookup"), "{url}");
        let query: ListingLookup = serde_json::from_str(body).unwrap();
        let status = digest_status.load(Ordering::SeqCst);
        if query.digests && status != 200 {
            return (status, "{}".to_owned());
        }
        let listings = query
            .keys
            .iter()
            .map(|key| {
                let text = match key.family.as_str() {
                    "unit" => "ignite-listing-parts 3",
                    "unit#part0" => chunks[0],
                    "unit#part1" => chunks[1],
                    "unit#part2" => chunks[2],
                    _ => return None,
                };
                Some(if query.digests && !presence_only.load(Ordering::SeqCst) {
                    ignite_store::hub::listings::digest(text)
                } else if query.presence_only {
                    String::new()
                } else {
                    text.to_owned()
                })
            })
            .collect();
        (
            200,
            serde_json::to_string(&ListingReply { listings }).unwrap(),
        )
    })
}

#[test]
fn rechecking_the_same_multipart_listing_sends_fewer_listing_requests() {
    use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};

    use ignite_core::protocol::hub::LookupRequest;

    let status = Arc::new(AtomicU16::new(200));
    let legacy = Arc::new(AtomicBool::new(false));
    let listing = concat!(
        r#"{"sources":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb","#,
        r#""checks":[{"check":"unit:one"},{"check":"unit:two"}]}"#,
    );
    let hub = multipart_hub(listing, Arc::clone(&status), Arc::clone(&legacy));
    let hash = ignite_core::ids::InputHash::new("b".repeat(64)).unwrap();
    let key = ListingKey {
        family: "unit".to_owned(),
        hash: hash.clone(),
    };
    let results = ["unit:one", "unit:two"].map(|name| ResultKey {
        check: name.parse().unwrap(),
        hash: hash.clone(),
        platform: None,
    });

    let keys = [
        key,
        ListingKey {
            family: "missing".to_owned(),
            hash,
        },
    ];
    let client = hub.client();
    for expected in [4, 2] {
        let before = hub.seen().len();
        let found = client.listings(&keys).unwrap();
        assert_eq!(found, [Some(listing.to_owned()), None]);
        let kept: crate::checks::listings::Kept =
            serde_json::from_str(found[0].as_deref().unwrap()).unwrap();
        assert!(
            kept.checks
                .iter()
                .map(|check| &check.check)
                .eq(results.iter().map(|key| &key.check))
        );
        assert_eq!(client.lookup(&results).unwrap(), [None, None]);

        let seen = hub.seen();
        let requests = &seen[before..];
        assert_eq!(requests.len(), expected + 1);
        let (verdict, listing_reads) = requests.split_last().unwrap();
        assert!(
            listing_reads
                .iter()
                .all(|r| r.url.ends_with("/listings/lookup"))
        );
        assert!(verdict.url.ends_with("/results/lookup"));
        let query: LookupRequest = serde_json::from_str(&verdict.body).unwrap();
        assert_eq!(query.keys, results);
    }

    status.store(503, Ordering::SeqCst);
    assert!(client.listings(&keys).is_err());
    status.store(200, Ordering::SeqCst);
    assert_eq!(
        client.listings(&keys).unwrap(),
        [Some(listing.to_owned()), None]
    );

    legacy.store(true, Ordering::SeqCst);
    let before = hub.seen().len();
    assert_eq!(
        client.listings(&keys).unwrap(),
        [Some(listing.to_owned()), None]
    );
    assert_eq!(
        hub.seen().len() - before,
        5,
        "legacy presence plus three full parts"
    );
}
