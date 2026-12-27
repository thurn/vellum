//! Uploads to a hub whose disk cannot hold the new pack beside the previous one.

use super::*;

#[test]
fn a_pack_that_fits_the_budget_still_needs_room_beside_the_previous_pack() {
    let dir = temp("keep-filesystem");
    let previous = "cloud-target-a.tar.zst";
    let incoming = "cloud-target-b.tar.zst";
    let files = ArtifactFiles::new(dir.join("artifacts"), 10)
        .with_keep(BTreeMap::from([("cloud-target".to_owned(), 1)]));
    files
        .write(previous, &mut &b"oldpack"[..], Some(7))
        .unwrap();
    let tight = files.clone().with_space_probe(|path| {
        assert!(path.ends_with("artifacts"));
        Ok(5)
    });

    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let address = server.server_addr().to_ip().unwrap();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let mut request = server.recv().unwrap();
            let response = ignite_hub::routes::artifacts::stream(
                &mut request,
                incoming,
                true,
                |_| true,
                &tight,
            );
            request.respond(response).unwrap();
        });
        let (status, body) = send(
            address,
            "PUT",
            &format!("/artifacts/{incoming}"),
            None,
            b"newpak",
        );
        let reply: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(status, 507);
        assert_eq!(
            reply["error"],
            "artifact filesystem is full: the temporary upload needs at least 6 B and the filesystem has 5 B available"
        );
    });

    // A stream without Content-Length can also reach the limit while replacing a pack.
    let streamed = tight.write(previous, &mut &b"newpak"[..], None);
    assert!(matches!(streamed, Err(Refused::Full(message)) if message.contains("filesystem")));
    assert_eq!(read_artifact(&tight, previous), b"oldpack");
    assert_eq!(fs::read_dir(dir.join("artifacts")).unwrap().count(), 1);

    // Once there is room, a retry can publish the new pack and retire the old one.
    files.write(incoming, &mut &b"newpak"[..], Some(6)).unwrap();
    assert_eq!(artifact_names(&files), [incoming]);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_full_disk_gives_up_the_mirrored_previous_pack_for_the_next_one() {
    let dir = temp("evict-mirrored");
    let store = dir.join("artifacts");
    let previous = "cloud-target-a.tar.zst";
    let incoming = "cloud-target-b.tar.zst";
    let files = ArtifactFiles::new(store, 100)
        .with_keep(BTreeMap::from([("cloud-target".to_owned(), 1)]))
        .with_mirror(&mirror_script(&dir), &dir)
        // A disk of 12 bytes, so the free space follows what the store holds.
        .with_space_probe(|path| {
            let used: u64 = fs::read_dir(path)?
                .map(|entry| entry.and_then(|e| e.metadata()).map(|m| m.len()))
                .sum::<std::io::Result<u64>>()?;
            Ok(12 - used)
        });
    files
        .write(previous, &mut &b"oldpack"[..], Some(7))
        .unwrap();
    files.wait_for_mirror();

    // Even without the previous pack there is no room for this one, so the previous stays.
    let huge = files.write(incoming, &mut &b"thirteen byte"[..], Some(13));
    assert!(matches!(huge, Err(Refused::Full(_))));
    assert_eq!(artifact_names(&files), [previous]);

    files
        .write(incoming, &mut &b"newpack"[..], Some(7))
        .unwrap();
    assert_eq!(artifact_names(&files), [incoming]);
    files.wait_for_mirror();
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn server_without_mirror_runner_evicts_mirrored_pack_when_mirror_configured() {
    let dir = temp("evict-mirror-configured");
    let store = dir.join("artifacts");
    let previous = "cloud-target-a.tar.zst";
    let incoming = "cloud-target-b.tar.zst";
    let base = ArtifactFiles::new(store.clone(), 100)
        .with_keep(BTreeMap::from([("cloud-target".to_owned(), 1)]))
        // A disk of 12 bytes, so the free space follows what the store holds.
        .with_space_probe(|path| {
            let used: u64 = fs::read_dir(path)?
                .map(|entry| entry.and_then(|e| e.metadata()).map(|m| m.len()))
                .sum::<std::io::Result<u64>>()?;
            Ok(12 - used)
        });
    base.write(previous, &mut &b"oldpack"[..], Some(7)).unwrap();
    // Simulate the marker written by upkeep's mirror pass.
    fs::write(store.join(format!(".mirrored-{previous}")), b"").unwrap();

    // Without mirror_configured, the server refuses to evict the mirrored pack.
    let refused = base.write(incoming, &mut &b"newpack"[..], Some(7));
    assert!(matches!(refused, Err(Refused::Full(_))));
    assert_eq!(artifact_names(&base), [previous]);

    // With mirror_configured (matching server.rs), it evicts the mirrored pack and succeeds.
    let configured = base.with_mirror_configured(true);
    configured
        .write(incoming, &mut &b"newpack"[..], Some(7))
        .unwrap();
    assert_eq!(artifact_names(&configured), [incoming]);
    let _ = fs::remove_dir_all(dir);
}
