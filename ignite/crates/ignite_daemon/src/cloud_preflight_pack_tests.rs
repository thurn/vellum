//! What cloud preflight does with a ticket when its build pack cannot be used.

use super::*;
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

fn no_room() -> PackOutcome {
    PackOutcome::NoRoom(NoRoom {
        reason: "even without app/target, the pack needs 22.0 GB, and the disk has 18.0 GB free"
            .to_owned(),
        missing: 4_000_000_000,
    })
}

fn cut_short() -> String {
    "reading the pack's first member: failed to fill whole buffer".to_owned()
}

#[test]
fn a_container_with_outputs_keeps_its_ticket_when_the_pack_does_not_fit_or_is_cut_short() {
    for (result, reason) in [
        (Ok(no_room()), "needs 22.0 GB"),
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
fn a_new_container_without_room_for_the_pack_releases_the_ticket_with_the_reason() {
    let (reply, releases) = start_with(Ok(no_room()), false);
    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(reply.text.contains("preflight fail"), "{}", reply.text);
    assert!(reply.text.contains("released T.2:"), "{}", reply.text);
    assert_eq!(releases.len(), 1);
    assert!(releases[0].contains("needs 22.0 GB"), "{}", releases[0]);
}
