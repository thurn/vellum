//! An installer against a signed release served in memory.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use ed25519_dalek::SigningKey;
use serde_json::json;

use super::*;
use crate::bootstrap::tests::{StubHttp, sign_manifest};
use crate::verify::hash_bytes;
use crate::{Current, Keys, Launch, Launches, Layout};

const ORIGIN: &str = "https://updates.example";
const COMMIT: &str = "1111111111111111111111111111111111111111";
const HOST: &[u8] = b"new host";
const GAME: &[u8] = b"game library";

struct Machine {
    _dir: tempfile::TempDir,
    exe: PathBuf,
    config: BootstrapConfig,
    http: StubHttp,
}

impl Machine {
    /// A machine that can reach a release of interface `major`, with or without game files.
    fn new(major: u32, game: bool) -> Machine {
        let dir = tempfile::tempdir().unwrap();
        let file = |path: &str, group: &str, bytes: &[u8]| {
            json!({"path": path, "group": group, "size": bytes.len(),
                   "sha256": hash_bytes(bytes), "zst": false})
        };
        let mut files = vec![file("host/Vellum.exe", "host", HOST)];
        if game {
            files.push(file("vellum_game.dll", "base", GAME));
        }
        let body = json!({
            "format": 1, "serial": 50, "sha": COMMIT, "built_at": "2026-12-24T00:00:00Z",
            "platform": "windows-x64", "interface": [major, 1], "save_format": 1,
            "host": {"serial": 48, "commit": COMMIT, "interface": [major, 0]},
            "files": files,
        })
        .to_string()
        .into_bytes();
        let (key, signature) = sign_manifest(&SigningKey::from_bytes(&[7; 32]), [1; 8], &body);
        let manifest = format!("{ORIGIN}/channel/public/windows-x64-setup.json");
        let routes = HashMap::from([
            (format!("{manifest}.sig"), (200, signature)),
            (manifest, (200, body)),
            (
                format!("{ORIGIN}/files/{}", hash_bytes(HOST)),
                (200, HOST.to_vec()),
            ),
            (
                format!("{ORIGIN}/files/{}", hash_bytes(GAME)),
                (200, GAME.to_vec()),
            ),
        ]);
        Machine {
            exe: dir.path().join("Programs/Vellum/Vellum.exe"),
            config: BootstrapConfig {
                origin: ORIGIN.to_owned(),
                channel: "public".to_owned(),
                platform: "windows-x64".to_owned(),
                interface_major: 0,
                keys: Keys::one(key),
                layout: Layout::new(&dir.path().join("data")),
            },
            http: StubHttp { routes },
            _dir: dir,
        }
    }

    fn install(&self) -> Result<u64, BootstrapError> {
        let cancel = AtomicBool::new(false);
        install(
            &self.config,
            &self.exe,
            false,
            &self.http,
            &cancel,
            &mut |_| {},
        )
    }

    fn game(&self) -> PathBuf {
        self.config.layout.version(COMMIT).join("vellum_game.dll")
    }

    fn current(&self) -> Option<Current> {
        Current::read(&self.config.layout.current_file()).unwrap()
    }
}

#[test]
fn installs_the_newest_host_and_game_of_an_interface_major_it_has_never_heard_of() {
    let machine = Machine::new(9, true);
    assert_eq!(machine.install(), Ok(50));
    assert_eq!(fs::read(&machine.exe).unwrap(), HOST);
    assert_eq!(fs::read(machine.game()).unwrap(), GAME);
    assert_eq!(machine.current().unwrap().current, COMMIT);
    // The next update compares its host with the serial of the one just installed.
    let host = RunningHost::locate(&machine.exe, Kind::WindowsExe).unwrap();
    assert_eq!(host.serial(&machine.config.layout), 48);
}

#[test]
fn running_it_again_repairs_a_broken_install() {
    let machine = Machine::new(2, true);
    machine.install().unwrap();
    let layout = &machine.config.layout;
    fs::write(machine.game(), b"damaged").unwrap();
    fs::write(&machine.exe, b"old host").unwrap();
    let mut current = machine.current().unwrap();
    current.mark_bad(COMMIT);
    current.write(&layout.current_file()).unwrap();
    let mut crashes = Launches::default();
    for started_ms in 0..6 {
        crashes.push(Launch {
            started_ms,
            commit: Some(COMMIT.to_owned()),
            seed: false,
            ran: false,
        });
    }
    crashes.write(&layout.launches_file()).unwrap();

    machine.install().unwrap();
    assert_eq!(fs::read(machine.game()).unwrap(), GAME);
    assert_eq!(fs::read(&machine.exe).unwrap(), HOST);
    assert!(!machine.current().unwrap().is_bad(COMMIT));
    assert_eq!(
        Launches::read(&layout.launches_file()).crashed_in_a_row(),
        0
    );

    fs::write(layout.current_file(), b"not json").unwrap();
    machine.install().unwrap();
    assert_eq!(machine.current().unwrap().current, COMMIT);
}

#[test]
fn a_release_with_no_game_files_installs_only_the_host() {
    let machine = Machine::new(3, false);
    machine.install().unwrap();
    assert_eq!(fs::read(&machine.exe).unwrap(), HOST);
    assert_eq!(machine.current(), None);
}

#[test]
fn a_failed_download_leaves_nothing_to_start() {
    let mut machine = Machine::new(2, true);
    let game = format!("{ORIGIN}/files/{}", hash_bytes(GAME));
    machine.http.routes.insert(game, (500, Vec::new()));
    assert!(matches!(machine.install(), Err(BootstrapError::Failed(_))));
    assert!(!machine.exe.exists());
}
