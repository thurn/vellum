//! A signed Linux release served through the updater's HTTP interface. The
//! library probes are simulated so the installer can also run on macOS.

use std::fmt::Write as _;
use std::fs;
use std::io::{self, Cursor};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use sha2::{Digest, Sha256};
use vellum_update::fetch::{Http, Request, Response};
use vellum_update::host_replace::{HOST_VERSION, HostVersion};
use vellum_update::setup::Progress;

use crate::config::{Config, default_dir};
use crate::launcher::Options;
use crate::preflight::{Missing, PreflightReport};

const HOST: &[u8] = br#"#!/bin/sh
printf "%s\n" "$@"
"#;
const GAME: &[u8] = b"game library";
const KEY: &str = "RWQxMjM0NTY3OE0ApFDKW4ngVfO14Mv/LZKUh5wMsMSvBf7KsYtEfy5c";
const SIGNATURE: &[u8] = b"untrusted comment: test
RWQxMjM0NTY3OMygK5BNYo3/dK7eJX5B42Ol0P//rO8oO+6UTz+m2lui0NQ+dCWafj7xQXLViEU3zNKUfUyhHwmZfKo6vuIXHQE=
trusted comment: test
SeC8eNK3IUyTR3UXUyKYk/f/uV43R4lYhv6hCAJ03fv1DHaURZzpJaBGf9ovuhIhVKgthiEomAFiskDxla7QDg==
";
const MANIFEST: &[u8] = br#"{
  "format": 1,
  "serial": 11,
  "sha": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  "built_at": "2026-12-01T00:00:00Z",
  "platform": "linux-x64",
  "interface": [
    2,
    0
  ],
  "save_format": 1,
  "host": {
    "serial": 7,
    "commit": "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
    "interface": [
      2,
      0
    ]
  },
  "files": [
    {
      "path": "host/vellum_desktop",
      "group": "host",
      "sha256": "7e998587598d3741fd7fc32e4d6a8e67fcfab6c3a17d4d5cb36c579f4f97be01",
      "size": 29,
      "zst": false
    },
    {
      "path": "libvellum_game.so",
      "group": "base",
      "sha256": "07c52463fd16ec37496947fc381fbb2d6cb2e16268828a123960a1d980a7ffda",
      "size": 12,
      "zst": false
    }
  ]
}"#;

pub(crate) struct Folder(pub(crate) PathBuf);

impl Folder {
    pub(crate) fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("vellum-launcher-{}-{name}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn remembers_an_absolute_install_directory() {
    let folder = Folder::new("config");
    let home = &folder.0;
    let dir = default_dir(Some("relative".into()), Some(home.clone())).unwrap();
    assert_eq!(dir, home.join(".config/com.playvellum"));
    assert_eq!(
        default_dir(Some(home.clone()), None).unwrap(),
        home.join("com.playvellum")
    );
    let mut config = Config::read(&dir, home).unwrap();
    assert_eq!(config.install_dir, home.join("Games/Vellum"));
    config.install_dir = home.join("Other Folder");
    config.save(&dir).unwrap();
    assert_eq!(
        Config::read(&dir, home).unwrap().install_dir,
        config.install_dir
    );
    fs::write(dir.join("launcher.json"), r#"{"install_dir":"relative"}"#).unwrap();
    assert!(Config::read(&dir, home).is_err());
}

#[test]
fn only_regular_executables_can_skip_installation() {
    let folder = Folder::new("fast");
    let config = Config {
        install_dir: folder.0.clone(),
    };
    let path = config.executable();
    assert!(!config.installed());
    fs::create_dir(&path).unwrap();
    assert!(!config.installed());
    fs::remove_dir(&path).unwrap();
    fs::write(&path, HOST).unwrap();
    assert!(!config.installed());
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(config.installed());
}

#[test]
fn reports_all_missing_libraries_and_directory_errors() {
    let folder = Folder::new("preflight");
    let file = folder.0.join("file");
    fs::write(&file, []).unwrap();
    let report = PreflightReport::check(&file, |_| false);
    assert!(!report.ready());
    assert_eq!(
        report.missing,
        [Missing::Devices, Missing::Audio, Missing::Graphics]
    );
    let message = report.to_string();
    assert!(message.contains(file.to_str().unwrap()));
    assert!(message.contains("sudo apt install libudev1 libasound2 libvulkan1"));
    assert!(message.contains("sudo dnf install systemd-libs alsa-lib vulkan-loader"));
    assert!(message.contains("sudo pacman -S systemd-libs alsa-lib vulkan-icd-loader"));
    for missing in ["libvulkan.so.1", "libGL.so.1"] {
        let report = PreflightReport::check(&folder.0, |name| name != missing);
        assert!(report.ready(), "{report}");
    }
    assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 1);
}

fn file_path(content: &[u8]) -> String {
    let mut path = String::from("/files/");
    for byte in Sha256::digest(content) {
        write!(path, "{byte:02x}").unwrap();
    }
    path
}

const ORIGIN: &str = "https://release.example";

struct Release<'a> {
    host: &'a [u8],
    signature: &'a [u8],
}

impl Http for Release<'_> {
    fn get(&self, request: &Request<'_>) -> io::Result<Response> {
        let path = request.url.strip_prefix(ORIGIN).unwrap();
        let body = match path {
            "/channel/public/linux-x64-setup.json" => MANIFEST,
            "/channel/public/linux-x64-setup.json.sig" => self.signature,
            _ if path == file_path(HOST) => self.host,
            _ if path == file_path(GAME) => GAME,
            _ => panic!("unexpected request {path}"),
        };
        Ok(Response {
            status: 200,
            etag: None,
            length: None,
            body: Box::new(Cursor::new(body.to_vec())),
        })
    }
}

fn run(folder: &Folder, host: &[u8], signature: &[u8]) -> Result<Vec<Progress>, String> {
    let key = folder.0.join("key");
    fs::write(&key, KEY).unwrap();
    let options = Options::parse(vec![
        "--headless".into(),
        "--origin".into(),
        ORIGIN.into(),
        "--data-dir".into(),
        folder.0.clone().into(),
        "--config-dir".into(),
        folder.0.join("config").into(),
        "--public-key".into(),
        key.into(),
    ])
    .unwrap();
    let mut events = Vec::new();
    options
        .prepare(
            |_| Release { host, signature },
            |_| true,
            &AtomicBool::new(false),
            |event| events.push(event),
        )
        .map_err(|error| error.to_string())?;
    Ok(events)
}

#[test]
fn a_fresh_install_keeps_the_game_and_host_together() {
    let folder = Folder::new("fresh");
    run(&folder, HOST, SIGNATURE).unwrap();
    let config = Config::read(&folder.0.join("config"), &folder.0).unwrap();
    assert_eq!(config.install_dir, folder.0.join("Games/Vellum"));
    assert!(config.installed());
    assert!(config.install_dir.join("update/current.json").is_file());
    assert!(!folder.0.join("update").exists());
}

#[test]
fn installs_signed_release_then_starts_offline_with_arguments() {
    let folder = Folder::new("install");
    let dir = folder.0.join("Other Drive/Vellum");
    Config {
        install_dir: dir.clone(),
    }
    .save(&folder.0.join("config"))
    .unwrap();
    let events = run(&folder, HOST, SIGNATURE).unwrap();
    assert_eq!(events.first(), Some(&Progress::Checking));
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Progress::Host { .. }))
    );
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Progress::Game(_)))
    );
    assert_eq!(events.last(), Some(&Progress::Installing));
    let executable = dir.join("vellum_desktop");
    assert_eq!(fs::read(&executable).unwrap(), HOST);
    assert_eq!(
        fs::metadata(&executable).unwrap().permissions().mode() & 0o777,
        0o755
    );
    let version: HostVersion =
        serde_json::from_slice(&fs::read(dir.join(HOST_VERSION)).unwrap()).unwrap();
    assert_eq!(version.serial, 7);
    // The host and the game of a release can be builds of different commits.
    assert_eq!(version.commit, "b".repeat(40));
    let game = "a".repeat(40);
    let data = folder.0.join("Player Data");
    let layout = vellum_update::Layout::for_linux_host(&data, &executable);
    assert_eq!(layout.root(), dir.join("update"));
    assert_eq!(layout.data_dir(), data);
    assert!(!folder.0.join("update").exists());
    assert!(!data.exists());
    assert_eq!(
        fs::read(layout.version(&game).join("libvellum_game.so")).unwrap(),
        GAME
    );
    assert_eq!(
        vellum_update::Current::read(&layout.current_file())
            .unwrap()
            .unwrap()
            .current,
        game
    );
    let config_dir = folder.0.join("config");
    assert!(config_dir.join("launcher.json").is_file());
    let mut args = vec![
        "--config-dir".into(),
        config_dir.into(),
        "--data-dir".into(),
        folder.0.join("other").into(),
        "--channel".into(),
        "public".into(),
    ];
    let cancel = AtomicBool::new(false);
    let output = Options::parse(args.clone())
        .unwrap()
        .prepare(
            crate::launcher::http,
            |_| panic!("unnecessary probe"),
            &cancel,
            |_| panic!("unexpected download"),
        )
        .unwrap()
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, b"--channel\npublic\n");
    for flag in ["--headless", "--offscreen"] {
        let mut flags = args.clone();
        flags.push(flag.into());
        let command = Options::parse(flags)
            .unwrap()
            .prepare(crate::launcher::http, |_| false, &cancel, |_| {})
            .unwrap();
        assert!(
            command
                .get_args()
                .eq(["--channel", "public", "--offscreen"])
        );
    }
    args.push("--reinstall".into());
    assert!(
        Options::parse(args)
            .unwrap()
            .prepare(crate::launcher::http, |_| false, &cancel, |_| {})
            .is_err()
    );
}

#[test]
fn rejects_tampered_host_or_signature_before_publishing() {
    let folder = Folder::new("corrupt");
    let mut changed = HOST.to_vec();
    changed[0] ^= 1;
    let error = run(&folder, &changed, SIGNATURE).unwrap_err();
    assert!(error.contains("SHA-256"), "{error}");
    let error = run(&folder, HOST, b"invalid").unwrap_err();
    assert!(error.contains("signature"), "{error}");
    assert!(!folder.0.join("Games/Vellum/vellum_desktop").exists());
    assert!(!folder.0.join("config/launcher.json").exists());
}

#[test]
fn uninstall_only_removes_the_installed_game_after_authorization() {
    let folder = Folder::new("uninstall");
    let config = folder.0.join("config");
    let dir = folder.0.join("Other Drive/Vellum");
    let data = folder.0.join("share/com.playvellum");
    let exe = dir.join("vellum_desktop");
    Config {
        install_dir: dir.clone(),
    }
    .save(&config)
    .unwrap();
    run(&folder, HOST, SIGNATURE).unwrap();
    fs::create_dir_all(&data).unwrap();
    fs::write(data.join("save"), "deck").unwrap();
    fs::write(dir.join("keep"), "other").unwrap();
    let denied = crate::uninstall::remove(&exe, &data, &config, &folder.0, || {
        Err(io::Error::from(io::ErrorKind::PermissionDenied))
    });
    assert!(denied.is_err());
    assert!(exe.exists());
    assert!(dir.join("update/current.json").exists());
    assert!(config.join("launcher.json").exists());
    crate::uninstall::remove(&exe, &data, &config, &folder.0, || Ok(())).unwrap();
    assert!(!config.join("launcher.json").exists());
    assert!(!dir.join(HOST_VERSION).exists());
    assert!(!exe.exists());
    assert!(!dir.join("update").exists());
    assert!(data.join("save").exists());
    assert!(dir.join("keep").exists());
}

#[test]
fn uninstall_of_an_archive_keeps_another_install_and_removes_its_own_shortcut() {
    let folder = Folder::new("archive-uninstall");
    let config = folder.0.join("config");
    let dir = folder.0.join("50% off");
    let base = folder.0.join("share");
    let data = base.join("com.playvellum");
    let exe = dir.join("vellum_desktop");
    let entry = base.join("applications/com.playvellum.desktop");
    run(&folder, HOST, SIGNATURE).unwrap();
    fs::create_dir_all(data.join("update/store")).unwrap();
    fs::create_dir_all(entry.parent().unwrap()).unwrap();
    fs::create_dir_all(&dir).unwrap();
    fs::write(&entry, vellum_update::paths::linux_menu_entry(&exe)).unwrap();
    fs::write(&exe, HOST).unwrap();
    fs::write(dir.join(HOST_VERSION), r#"{"serial":7,"commit":"abc"}"#).unwrap();
    crate::uninstall::remove(&exe, &data, &config, &folder.0, || {
        panic!("different installation")
    })
    .unwrap();
    assert!(!dir.exists());
    assert!(!entry.exists());
    assert!(!data.join("update").exists());
    assert!(config.join("launcher.json").exists());
    assert!(Config::read(&config, &folder.0).unwrap().installed());
}
