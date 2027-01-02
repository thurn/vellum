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
        let checks = (0..2)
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
        let json = serde_json::to_string(&Kept {
            sources: key.hash.clone(),
            checks,
            reads: None,
            packages: None,
            digest_inputs: None,
        })
        .unwrap();
        // Each listing fits under the client's limit, and the combined response exceeds it.
        let mut listing = " ".repeat(5 * 1024 * 1024);
        listing.push_str(&json);
        listing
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

/// One family's large listing used to take the small ones of every other family with it.
#[test]
fn a_part_that_cannot_be_read_leaves_the_other_listings() {
    let hub = FakeHttpHub::start(|_, _, body| {
        let lookup: ListingLookup = serde_json::from_str(body).unwrap();
        if lookup.keys[0].family == "large#part1" {
            return (500, "{}".to_owned());
        }
        let listings = lookup
            .keys
            .iter()
            .map(|key| match key.family.as_str() {
                "large" => Some("ignite-listing-parts 2".to_owned()),
                "absent" => None,
                family => Some(format!("[{family}]")),
            })
            .collect();
        (
            200,
            serde_json::to_string(&ListingReply { listings }).unwrap(),
        )
    });
    let key = |family: &str| ListingKey {
        family: family.to_owned(),
        hash: ignite_core::ids::InputHash::new("b".repeat(64)).unwrap(),
    };
    let client = hub.client();
    assert_eq!(
        client
            .listings(&[key("large"), key("small"), key("absent")])
            .unwrap(),
        [None, Some("[small]".to_owned()), None]
    );
    assert!(
        client.listings(&[key("large"), key("absent")]).is_err(),
        "a lookup from which no listing arrived reports why"
    );
}

#[test]
fn a_compressed_reply_is_read() {
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let port = server.server_addr().to_ip().unwrap().port();
    let answering = std::thread::spawn(move || {
        let mut request = server.recv().unwrap();
        let lookup: ListingLookup = serde_json::from_reader(request.as_reader()).unwrap();
        let frame = zstd::encode_all(&br#"{"listings": ["[1]", null]}"#[..], 1).unwrap();
        request
            .respond(tiny_http::Response::from_data(frame))
            .unwrap();
        lookup
    });
    let client = quick(HubClient::with_base(
        format!("http://127.0.0.1:{port}/test/api"),
        "secret",
        "m-1",
    ));
    let key = |family: &str| ListingKey {
        family: family.to_owned(),
        hash: ignite_core::ids::InputHash::new("b".repeat(64)).unwrap(),
    };
    let found = client.listings(&[key("unit"), key("other")]).unwrap();
    assert_eq!(found, [Some("[1]".to_owned()), None]);
    assert!(
        answering.join().unwrap().zstd,
        "the client asks for a frame"
    );
}

#[test]
fn cloud_gate_history_batches_cost_rows_and_follows_changed_cursors() {
    use std::sync::atomic::{AtomicBool, Ordering};

    use crate::checks::Deadline;
    use crate::checks::sources::CheckHistory as _;
    use crate::cloud_hub::CloudHistory;
    use ignite_core::fakes::FakeClock;
    use ignite_core::protocol::hub::CheckState;

    let older_hub = Arc::new(AtomicBool::new(true));
    let older = Arc::clone(&older_hub);
    let hub = FakeHttpHub::start(move |method, url, _| {
        assert_eq!(method, "GET");
        assert!(url.starts_with("/cloud/v1/checks/stats?family=unit&limit="));
        let with_areas = url.contains("&area=src");
        let after_first = url.ends_with("&after=unit%3Aa");
        let fits_together =
            !older.load(Ordering::SeqCst) && url.contains("limit=32768") && !with_areas;
        let names: &[_] = match (after_first, fits_together) {
            (true, _) => &[("unit:b", if with_areas { "off" } else { "on" })],
            (false, true) => &[("unit:a", "on"), ("unit:b", "on")],
            (false, false) => &[("unit:a", "on")],
        };
        let checks: Vec<_> = names
            .iter()
            .map(|(name, state)| {
                serde_json::json!({
                    "check": name,
                    "family": "unit",
                    "state": state,
                    "areas": [],
                    "median_cost": 1.0,
                    "unit": "billions"
                })
            })
            .collect();
        let reply = serde_json::json!({
            "family": "unit",
            "family_rate": 0.0,
            "checks": checks,
            "next_after": (!after_first && !fits_together).then_some("unit:a")
        });
        (200, reply.to_string())
    });
    let history = CloudHistory(Arc::new(crate::cloud::tests::cloud_hub(hub.port)));
    let clock = FakeClock::new(Timestamp::EPOCH);
    let read = |areas: &[String]| {
        let deadline = Deadline::after(&clock, Duration::from_secs(30));
        history.stats_by("unit", areas, deadline).unwrap()
    };

    let no_areas = [String::new()];
    let before = read(&no_areas);
    assert_eq!(hub.seen().len(), 2);
    assert_eq!(before.checks.len(), 2);

    older_hub.store(false, Ordering::SeqCst);
    assert_eq!(read(&no_areas), before);
    assert_eq!(
        hub.seen().len(),
        3,
        "the same history now takes one request"
    );

    let changed = read(&["src".to_owned()]);
    assert_eq!(changed.checks[1].state, CheckState::Off);
    let seen = hub.seen();
    assert_eq!(seen.len(), 5);
    assert!(seen[1].url.ends_with("&after=unit%3Aa"));
    assert!(seen[4].url.ends_with("&area=src&after=unit%3Aa"));
    assert!(
        seen.iter()
            .all(|request| request.authorization.as_deref() == Some("Bearer igcw_00ff"))
    );
}

#[test]
fn check_history_asks_for_zstd_and_decodes_compressed_and_plain_pages() {
    use std::sync::atomic::{AtomicBool, Ordering};

    use crate::checks::sources::{CheckHistory as _, HubHistory};
    use crate::cloud_hub::CloudHistory;

    let compress = Arc::new(AtomicBool::new(true));
    let compress_flag = Arc::clone(&compress);
    let server = Arc::new(tiny_http::Server::http("127.0.0.1:0").unwrap());
    let port = server.server_addr().to_ip().unwrap().port();
    let thread_server = Arc::clone(&server);
    let thread = std::thread::spawn(move || {
        for request in thread_server.incoming_requests() {
            assert_eq!(request.method().as_str(), "GET");
            assert!(
                request.url().contains("&zstd=1"),
                "expected zstd=1 in {}",
                request.url()
            );
            let body = serde_json::json!({
                "family": "unit",
                "family_rate": 0.0,
                "checks": [{
                    "check": "unit:a",
                    "family": "unit",
                    "state": "on",
                    "areas": [],
                    "median_cost": 1.0,
                    "unit": "billions"
                }],
                "next_after": null
            })
            .to_string()
            .into_bytes();
            let payload = if compress_flag.load(Ordering::SeqCst) {
                zstd::encode_all(body.as_slice(), 1).unwrap()
            } else {
                body
            };
            let _ = request.respond(tiny_http::Response::from_data(payload).with_status_code(200));
        }
    });

    let direct = HubHistory {
        base: format!("http://127.0.0.1:{port}"),
        token: "t".into(),
    };
    let packed = direct.stats_in_day("unit", &[], 20820, None).unwrap();
    assert_eq!(packed.checks.len(), 1);

    let cloud = CloudHistory(Arc::new(crate::cloud::tests::cloud_hub(port)));
    let cloud_packed = cloud.stats_in("unit", &[]).unwrap();
    assert_eq!(cloud_packed.checks.len(), 1);

    // Older hubs ignore `zstd=1` and answer in plain JSON.
    compress.store(false, Ordering::SeqCst);
    assert_eq!(
        direct.stats_in_day("unit", &[], 20820, None).unwrap(),
        packed
    );
    assert_eq!(cloud.stats_in("unit", &[]).unwrap(), cloud_packed);

    server.unblock();
    thread.join().unwrap();
}
