"""Smoke of the packaged desktop host (`native-package` on macOS, `client-windows-package`
under Wine).

The publish packers build the installers with ad-hoc signing on macOS and without signing on
Windows. The desktop host's test hooks accept a signing key made for the run and let it
draw offscreen. The release uses the checkout's card store and audio files.

On macOS the host inside `Vellum.app` starts with a fresh home folder. Under Wine,
`VellumSetup.exe` uses the `VELLUM_TEST_*` variables to install into a temporary folder,
then starts the installed host.

Both hosts must download a signed release from loopback, load the expected commit, present
frames, and exit cleanly.
Proxy variables point at a closed local port for requests outside the test server.
"""

from __future__ import annotations

import hashlib
import http.server
import json
import os
import re
import shutil
import subprocess
import tempfile
import threading
from functools import partial
from pathlib import Path

from .. import paths as repo_paths, system, windows_cross
from ..publish import manifest, minisign, pack_macos, pack_windows
from . import paths, release_build, swap_check

COMMIT = "3333333333333333333333333333333333333333"
SERIAL = 1
RUN_MS = 3000
PROCESS_TIMEOUT_S = 120
# What the host prints when its offscreen run ends.
FRAMES_RE: re.Pattern[str] = re.compile(r"^offscreen: (\d+) frames in \d+ ms$")
BUILD_INFO = "test-hook: build-info "
# Closed on every machine: nothing listens on the discard port, so a request through it fails.
DEAD_PROXY = "http://127.0.0.1:9"
UNINSTALL_KEY = "Software\\VellumPackageCheck"


class PackageCheckError(RuntimeError):
    """Why a packaged-host check failed."""


def stage_build(
    built: Path,
    platform: str,
    host: Path,
    library: Path,
    secret_key: minisign.SecretKey,
) -> tuple[bytes, bytes]:
    """Lays the release build folder the packers read (`host`, `library`, the card store and the
    audio files) in `built`, and returns the release manifest and its signature."""
    win = platform == "windows-x64"
    plat = "win32" if win else "darwin"
    built.mkdir(parents=True, exist_ok=True)
    shutil.copy2(host, built / release_build.host_name(plat))
    shutil.copy2(library, built / release_build.library_name(plat))
    if not win:
        pack_macos.prepare_library(built, identity=pack_macos.ADHOC_IDENTITY)
    # The release build's own names, so a release laid out where the library does not look fails
    # here rather than in a player's installed app.
    for source, name in release_build.default_data_files(repo_paths.REPO):
        if release_build.file_group(name) != "base":
            continue
        dest = built / name
        if source.is_dir():
            shutil.copytree(source, dest, copy_function=swap_check.link_or_copy)
        else:
            dest.parent.mkdir(parents=True, exist_ok=True)
            swap_check.link_or_copy(source, dest)
    entries = []
    for file in sorted(p for p in built.rglob("*") if p.is_file()):
        rel = file.relative_to(built).as_posix()
        if rel == release_build.host_name(plat):
            continue
        digest = hashlib.sha256(file.read_bytes()).hexdigest()
        entries.append(manifest.FileEntry(rel, digest, file.stat().st_size))
    major, minor = swap_check.interface_version()
    release = manifest.build(
        SERIAL,
        COMMIT,
        "2026-12-01T00:00:00Z",
        platform,
        (major, minor),
        1,
        entries,
        [],
    )
    body = manifest.to_bytes(release)
    signature = minisign.sign(
        secret_key, body, trusted_comment="timestamp:1764669600\tfile:manifest.json"
    )
    return body, signature


def run(
    command: list[str], env: dict[str, str], cwd: Path | None = None
) -> tuple[int, list[str]]:
    """Runs `command` to its end and gives its exit status and output lines. A hang is killed
    after `PROCESS_TIMEOUT_S`."""
    process = subprocess.Popen(
        command,
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        env=env,
        cwd=cwd,
    )
    output = process.stdout
    if output is None:
        raise PackageCheckError("the process's output is not a pipe")
    watchdog = threading.Timer(PROCESS_TIMEOUT_S, process.kill)
    watchdog.start()
    try:
        lines = [line.rstrip("\n") for line in output]
        return process.wait(), lines
    finally:
        watchdog.cancel()
        output.close()
        if process.poll() is None:
            process.kill()
            process.wait()


def offline(env: dict[str, str]) -> dict[str, str]:
    """Block requests outside the loopback release server and clear `VELLUM_PROFILE`."""
    out = {k: v for k, v in env.items() if k != "VELLUM_PROFILE"}
    for name in ("HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY"):
        out[name] = DEAD_PROXY
        out[name.lower()] = DEAD_PROXY
    out["NO_PROXY"] = out["no_proxy"] = "127.0.0.1"
    out["VELLUM_NO_DIALOG"] = "1"
    return out


def check_run(label: str, code: int, lines: list[str]) -> int:
    """Checks that the host presented frames from the expected library and exited cleanly."""
    output = "\n".join(lines)
    if code != 0:
        raise PackageCheckError(f"{label} exited with status {code}:\n{output}")
    frames = next(
        (int(m.group(1)) for line in lines if (m := FRAMES_RE.match(line))), None
    )
    if not frames:
        raise PackageCheckError(f"{label} presented no frames:\n{output}")
    info = next(
        (
            json.loads(line.removeprefix(BUILD_INFO))
            for line in lines
            if line.startswith(BUILD_INFO)
        ),
        None,
    )
    if info is None or info.get("commit") != COMMIT:
        raise PackageCheckError(
            f"{label} did not load release {COMMIT}; build info {info!r}:\n{output}"
        )
    return frames


def stage_release(
    directory: Path, body: bytes, signature: bytes, *, built: Path | None = None
) -> None:
    """Lays out the channel manifest and its content-addressed files for the test server."""
    release = manifest.parse(body)
    channel = directory / manifest.channel_key(
        "public", release.platform, release.interface[0]
    )
    channel.parent.mkdir(parents=True)
    channel.write_bytes(body)
    channel.with_suffix(".json.sig").write_bytes(signature)
    # The Windows packer already stages the channel files in its output directory.
    if built is None:
        return
    files = directory / "files"
    files.mkdir()
    for entry in release.files:
        target = files / entry.sha256
        if not target.exists():
            swap_check.link_or_copy(built / entry.path, target)


class QuietReleaseHandler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, format: str, *args: object) -> None:
        """The host reports any failed request."""


def run_bootstrap(
    label: str, command: list[str], env: dict[str, str], published: Path, data: Path
) -> int:
    """Serve the signed release for first launch and verify that the host installed it."""
    handler = partial(QuietReleaseHandler, directory=str(published))
    with http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler) as server:
        thread = threading.Thread(target=server.serve_forever)
        thread.start()
        origin = f"http://127.0.0.1:{server.server_port}"
        try:
            code, lines = run(
                command
                + ["--update-origin", origin, "--offscreen", "--for", str(RUN_MS)],
                offline(env),
            )
        finally:
            server.shutdown()
            thread.join()
    frames = check_run(label, code, lines)
    if not (data / "update" / "versions" / COMMIT / "manifest.json").is_file():
        raise PackageCheckError(f"{label} did not install release {COMMIT}")
    return frames


def macos() -> None:
    """Bootstraps the ad-hoc `Vellum.app` from a signed release on loopback."""
    host = swap_check.build_host()
    with tempfile.TemporaryDirectory(prefix="vellum-package-check-") as scratch_name:
        scratch = Path(scratch_name)
        secret_key = minisign.generate()
        key_file = scratch / "public.key"
        key_file.write_text(secret_key.public().file_text(), encoding="utf-8")
        library = swap_check.build_game_library(COMMIT, scratch / "game.dylib")
        built = scratch / "built"
        body, signature = stage_build(
            built, "macos-arm64", host.executable, library, secret_key
        )
        package = pack_macos.pack(
            COMMIT,
            built,
            body,
            signature,
            out_dir=scratch / "package",
            identity=pack_macos.ADHOC_IDENTITY,
            library_signed=True,
        )
        executable = package.app / "Contents" / "MacOS" / pack_macos.APP_NAME
        home = scratch / "home"
        home.mkdir()
        published = scratch / "published"
        stage_release(published, body, signature, built=built)
        frames = run_bootstrap(
            "the packaged host",
            [str(executable), "--public-key", str(key_file)],
            {**os.environ, "HOME": str(home)},
            published,
            swap_check.NATIVE.data_dir_for_home(home),
        )
        print(f"native-package: {frames} frames after first-launch bootstrap")


def build_windows_artifacts(commit: str) -> tuple[Path, Path]:
    """Cross-builds the `test-hooks` host and the game library for Windows into the workspace's
    `target/windows-package`, and gives their paths."""
    lacking = windows_cross.missing()
    if lacking is not None:
        raise PackageCheckError(lacking)
    target_dir = paths.WORKSPACE / "target" / "windows-package"
    base = ["cargo", "xwin"]
    flags = ["--locked", "--target", windows_cross.TARGET]
    flags += repo_paths.own_target_args(target_dir)
    for setting in windows_cross.CHECK_PROFILE_CONFIG:
        flags += ["--config", setting]
    commands = [
        [*base, "build", *flags, "-p", "vellum_desktop", "--features", "test-hooks"],
        [
            *[*base, "rustc", *flags, "-p", "vellum_client", "--lib"],
            *["--crate-type", "cdylib", "--no-default-features"],
        ],
    ]
    env = windows_cross.environment({**os.environ, "VELLUM_COMMIT": commit})
    with system.file_lock(paths.build_lock()):
        for command in commands:
            if subprocess.run(command, cwd=paths.WORKSPACE, env=env).returncode != 0:
                raise PackageCheckError(f"{' '.join(command[:4])} failed")
    debug = target_dir / windows_cross.TARGET / "debug"
    host = debug / "vellum_desktop.exe"
    library = debug / release_build.cdylib_name("vellum_client", "win32")
    for file in (host, library):
        if not file.is_file():
            raise PackageCheckError(f"the cross-build left no {file}")
    return host, library


def windows_path(wine: Path, env: dict[str, str], unix: Path) -> str:
    return subprocess.check_output(
        [str(wine), "winepath", "-w", str(unix)], env=env, text=True
    ).strip()


def windows() -> None:
    """Packs `VellumSetup.exe` unsigned and runs it under Wine into a temporary install folder,
    which starts the installed host offscreen."""
    wine, why = windows_cross.wine_ready()
    if wine is None:
        raise PackageCheckError(why or "Wine is missing")
    with tempfile.TemporaryDirectory(prefix="vellum-package-check-") as scratch_name:
        scratch = Path(scratch_name)
        host, library = build_windows_artifacts(COMMIT)
        secret_key = minisign.generate()
        key_file = scratch / "public.key"
        key_file.write_text(secret_key.public().file_text(), encoding="utf-8")
        built = scratch / "built"
        body, signature = stage_build(built, "windows-x64", host, library, secret_key)
        package = pack_windows.pack(
            COMMIT,
            built,
            body,
            signature,
            out_dir=scratch / "package",
            unsigned=True,
        )
        published = package.installer.parent
        stage_release(published, body, signature)
        env = windows_cross.wine_environment(wine)
        data, install, menu = (scratch / n for n in ("data", "install", "menu"))
        for folder in (data, menu):
            folder.mkdir()
        key = f"{UNINSTALL_KEY}{os.getpid()}"
        env.update(
            VELLUM_TEST_INSTALL_DIR=windows_path(wine, env, install),
            VELLUM_TEST_START_MENU_DIR=windows_path(wine, env, menu),
            VELLUM_TEST_UNINSTALL_KEY=key,
        )
        try:
            frames = run_bootstrap(
                "the installed host",
                [str(wine), str(package.installer)]
                + ["--public-key", windows_path(wine, env, key_file)]
                + ["--data-dir", windows_path(wine, env, data)],
                env,
                published,
                data,
            )
        finally:
            subprocess.run(
                [str(wine), "reg", "delete", f"HKCU\\{key}", "/f"],
                env=env,
                capture_output=True,
            )
        for installed in (install / "Vellum.exe", install / "host-version.json"):
            if not installed.is_file():
                raise PackageCheckError(f"the installer left no {installed}")
        print(f"client-windows-package: {frames} frames from the installed host")
