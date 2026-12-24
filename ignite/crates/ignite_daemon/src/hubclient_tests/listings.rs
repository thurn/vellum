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
