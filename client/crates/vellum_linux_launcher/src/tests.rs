//! A signed Linux release served over loopback. Only the library probes are
//! simulated so the installer can also run on a macOS build worker.

use std::fmt::Write as _;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use sha2::{Digest, Sha256};
use vellum_update::host_replace::{HOST_VERSION, HostVersion};

use crate::config::{Config, default_dir};
use crate::install::Progress;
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
    assert_eq!(config.install_dir, home.join("host"));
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

fn serve(listener: &TcpListener, host: &[u8], signature: &[u8]) {
    let executable = file_path(HOST);
    let library = file_path(GAME);
    for connection in listener.incoming() {
        let mut stream = connection.unwrap();
        let mut lines = BufReader::new(&stream).lines();
        let Some(request) = lines.next() else { return };
        let request = request.unwrap();
        for line in lines {
            if line.unwrap().is_empty() {
                break;
            }
        }
        let path = request.split_whitespace().nth(1).unwrap();
        let body = match path {
            "/channel/public/linux-x64.json" => MANIFEST,
            "/channel/public/linux-x64.json.sig" => signature,
            _ if path == executable => host,
            _ if path == library => GAME,
            _ => panic!("unexpected request {path}"),
        };
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
            body.len()
        )
        .unwrap();
        stream.write_all(body).unwrap();
    }
}

fn run(folder: &Folder, host: &[u8], signature: &[u8]) -> Result<Vec<Progress>, String> {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let key = folder.0.join("key");
    fs::write(&key, KEY).unwrap();
    let options = Options::parse(vec![
        "--headless".into(),
        "--origin".into(),
        format!("http://{addr}").into(),
        "--data-dir".into(),
        folder.0.clone().into(),
        "--config-dir".into(),
        folder.0.join("config").into(),
        "--public-key".into(),
        key.into(),
    ])
    .unwrap();
    std::thread::scope(|scope| {
        scope.spawn(move || serve(&listener, host, signature));
        let mut events = Vec::new();
        let result = options.prepare(
            |_| true,
            &AtomicBool::new(false),
            |event| events.push(event),
        );
        drop(TcpStream::connect(addr).unwrap());
        result.map(|_| events).map_err(|error| error.to_string())
    })
}

#[test]
fn installs_signed_release_then_starts_offline_with_arguments() {
    let folder = Folder::new("install");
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
    let dir = folder.0.join("host");
    let executable = dir.join("vellum_desktop");
    assert_eq!(fs::read(&executable).unwrap(), HOST);
    assert_eq!(
        fs::metadata(&executable).unwrap().permissions().mode() & 0o777,
        0o755
    );
    let version: HostVersion =
        serde_json::from_slice(&fs::read(dir.join(HOST_VERSION)).unwrap()).unwrap();
    assert_eq!(version.serial, 7);
    assert_eq!(version.commit, "a".repeat(40));
    let layout = vellum_update::Layout::new(&folder.0);
    assert_eq!(
        fs::read(layout.version(&version.commit).join("libvellum_game.so")).unwrap(),
        GAME
    );
    assert_eq!(
        vellum_update::Current::read(&layout.current_file())
            .unwrap()
            .unwrap()
            .current,
        version.commit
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
            .prepare(|_| false, &cancel, |_| {})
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
            .prepare(|_| false, &cancel, |_| {})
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
    assert!(!folder.0.join("host/vellum_desktop").exists());
    assert!(!folder.0.join("config/launcher.json").exists());
}
