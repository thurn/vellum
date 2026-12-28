//! What cloud preflight does with a ticket when its build pack cannot be used.

use super::*;
use crate::cloud_preflight_scope::cold_build_room;
use crate::trees::NoRoom;

/// Starts a ticket whose pack unpack gives `result`, in a container that has build outputs of
/// its own or not, and returns the reply and the notes of the releases.
fn start_with(result: Result<PackOutcome, String>, outputs: bool) -> (Reply, Vec<String>) {
    let toml = cloud_config_toml(r#"desktop = "needs fleet""#, "", true);
    let (world, launcher, dir) = cloud_world(&toml, Some(&toml));
    world
        .desk
        .add(ticket("T.2", "Engine work", "Edit `core/lib.rs`."));
    launcher.script(
        &["list-meter"],
        script_output(
            &dir,
            "meter.out",
            r#"{"check":"meter:rollouts","inputs":[],"digest":"d3700cb3ecde9999"}"#,
            0,
        ),
    );
    let packs = FakePacks::fitting();
    packs.set_unpack(result);
    packs.outputs.store(outputs, Ordering::Relaxed);
    let reply = run_start(&world, packs, "T.2");
    let _ = fs::remove_dir_all(&dir);
    let releases = world.desk.releases.lock().unwrap();
    let notes = releases.iter().map(|release| release.note.clone());
    (reply, notes.collect())
}

/// A pack that needs 41.8 GB without the folders that may be left out, on a disk with `free` GB
/// free.
fn no_room(free: u64) -> PackOutcome {
    PackOutcome::NoRoom(NoRoom {
        reason: format!(
            "even without app/target, the pack needs 41.8 GB, and the disk has {free}.0 GB free"
        ),
        missing: 41_800_000_000 - free * 1_000_000_000,
        free: free * 1_000_000_000,
    })
}

fn cut_short() -> String {
    "reading the pack's first member: failed to fill whole buffer".to_owned()
}

#[test]
fn a_container_with_outputs_keeps_its_ticket_when_the_pack_does_not_fit_or_is_cut_short() {
    for (result, reason) in [
        (Ok(no_room(5)), "needs 41.8 GB"),
        (Err(cut_short()), "failed to fill whole buffer"),
    ] {
        let (reply, releases) = start_with(result, true);
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert!(reply.text.contains("preflight pass"), "{}", reply.text);
        let kept = "pack     keeps the checkout's build outputs: ";
        assert!(reply.text.contains(kept), "{}", reply.text);
        assert!(reply.text.contains(reason), "{}", reply.text);
        assert!(releases.is_empty(), "{releases:?}");
    }
}

#[test]
fn a_new_container_builds_from_nothing_when_the_pack_is_cut_short() {
    let (reply, releases) = start_with(Err(cut_short()), false);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply.text.contains("the first build is a full one"),
        "{}",
        reply.text
    );
    assert!(releases.is_empty(), "{releases:?}");
}

#[test]
fn a_new_container_with_room_to_build_keeps_its_ticket_when_the_pack_is_oversized() {
    let (reply, releases) = start_with(Ok(no_room(15)), false);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("preflight pass"), "{}", reply.text);
    let full = "pack     none, so the first build is a full one: ";
    assert!(reply.text.contains(full), "{}", reply.text);
    assert!(reply.text.contains("needs 41.8 GB"), "{}", reply.text);
    assert!(releases.is_empty(), "{releases:?}");
}

#[test]
fn a_new_container_needs_the_largest_cold_build_of_its_gate_without_a_pack() {
    let manifest = Manifest::from_files(&[(
        PathBuf::from("checks/families.toml"),
        r#"[family.small]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["small-bin"]
list = "list"
run = "run {checks}"
inputs = ["core/**"]

[family.large]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["small-bin", "large-bin"]
list = "list"
run = "run {checks}"
inputs = ["core/**"]

[product.small-bin]
build = "build-small"
inputs = ["core/**"]
outputs = ["core/target/small"]
cold_gb = 5

[product.large-bin]
build = "build-large"
inputs = ["core/**"]
outputs = ["core/target/large"]
cold_gb = 13
"#
        .to_owned(),
    )])
    .unwrap();
    let room = |family: &str| cold_build_room(&manifest, &[family.to_owned()]);
    assert_eq!(room("small"), crate::trees::CLOUD_HEADROOM_BYTES);
    assert_eq!(room("large"), 13 * ignite_core::capacity::BYTES_PER_GB);
}

#[test]
fn a_new_container_without_room_to_build_releases_the_ticket_with_the_reason() {
    let (reply, releases) = start_with(Ok(no_room(9)), false);
    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(reply.text.contains("preflight fail"), "{}", reply.text);
    assert!(reply.text.contains("released T.2:"), "{}", reply.text);
    assert_eq!(releases.len(), 1);
    assert!(releases[0].contains("needs 41.8 GB"), "{}", releases[0]);
}
