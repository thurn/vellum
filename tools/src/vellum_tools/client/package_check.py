"""Smoke of the packaged desktop host (`native-package` on macOS, `client-windows-package`
under Wine).

The publish packers build the installers with ad-hoc signing on macOS and without signing on
Windows. The desktop host's test hooks accept a signing key made for the run and let it
draw offscreen. The release uses the checkout's card store and audio files.

On macOS the host inside `Vellum.app` starts with a fresh home folder. Under Wine,
`VellumSetup.exe` uses the `VELLUM_TEST_*` variables to install into a temporary folder,
then starts the installed host.

Both hosts must download a signed release from loopback, load the expected commit, present
frames, and exit cleanly. The loaded library must poll a separate loopback stub and send it
test analytics, a Sentry envelope, and a saved bug report. Proxy variables point at a closed
local port for requests outside the stubs.
"""

from __future__ import annotations

import hashlib
import http.server
import io
import json
import os
import re
import shutil
import subprocess
import tempfile
import threading
import zipfile
from collections.abc import Callable, Iterator
from contextlib import contextmanager
from dataclasses import replace
from functools import partial
from pathlib import Path

from .. import paths as repo_paths, system, windows_cross
from ..publish import manifest, minisign, pack_macos, pack_windows
from . import paths, phone_build, release_build, swap_check

COMMIT = "3333333333333333333333333333333333333333"
SERIAL = 1
SERVICE_FEATURE = "test-service-endpoints"
RUN_MS = 3000
PROCESS_TIMEOUT_S = 120
# What the host prints when its offscreen run ends.
FRAMES_RE: re.Pattern[str] = re.compile(r"^offscreen: (\d+) frames in \d+ ms$")
BUILD_INFO = "test-hook: build-info "
# Closed on every machine: nothing listens on the discard port, so a request through it fails.
DEAD_PROXY = "http://127.0.0.1:9"
UNINSTALL_KEY = "Software\\VellumPackageCheck"
TEST_EVENT = "package_check"
TEST_REPORT = "package-check"
TEST_REPORT_TEXT = b"# Packaged host check\n"
TEST_RECEIPT = "stub-receipt"
TEST_ENVELOPE = (
    b'{"event_id":"11111111111141118111111111111111"}\n'
    b'{"type":"event"}\n'
    b'{"event_id":"11111111111141118111111111111111","message":"Packaged host check"}\n'
)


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
    offered = None
    if win:
        # The installer gets the host from the release, as it gets the game.
        body = host.read_bytes()
        offered = manifest.HostRelease(SERIAL, COMMIT, (major, minor))
        entries.append(
            manifest.FileEntry(
                pack_windows.HOST_PATH,
                hashlib.sha256(body).hexdigest(),
                len(body),
                manifest.HOST_GROUP,
            )
        )
    release = manifest.build(
        SERIAL,
        COMMIT,
        "2026-12-01T00:00:00Z",
        platform,
        (major, minor),
        1,
        entries,
        [],
        offered,
    )
    return sign_release(release, secret_key)


def sign_release(
    release: manifest.Manifest, secret_key: minisign.SecretKey
) -> tuple[bytes, bytes]:
    body = manifest.to_bytes(release)
    return body, minisign.sign(
        secret_key, body, trusted_comment="timestamp:1764669600\tfile:manifest.json"
    )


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
    # The Windows run starts with the installer, which reads a manifest of its own.
    channel = directory / (
        manifest.channel_key("public", release.platform, release.interface[0])
        if release.host is None
        else manifest.setup_key("public", release.platform)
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


@contextmanager
def serve(handler: Callable[..., http.server.BaseHTTPRequestHandler]) -> Iterator[str]:
    """Serve requests on an ephemeral loopback port for the lifetime of the host run."""
    with http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler) as server:
        thread = threading.Thread(target=server.serve_forever)
        thread.start()
        try:
            yield f"http://127.0.0.1:{server.server_port}"
        finally:
            server.shutdown()
            thread.join()


def seed_services(data: Path, bugs: Path) -> None:
    """Leave consent and synthetic reports for the library to pick up on startup."""
    spool = data / "telemetry" / "spool"
    spool.mkdir(parents=True)
    settings = dict(
        version=3,
        muted=True,
        analytics_answered=True,
        collect_crash_reports=True,
        collect_gameplay_logs=True,
    )
    (data / "settings.json").write_text(json.dumps(settings), encoding="utf-8")
    # The first line of a spool item is JSON headers. Consent still applies to these items.
    (spool / "analytics-1-0.item").write_bytes(
        b"{}\n" + json.dumps([{"event": TEST_EVENT, "properties": {}}]).encode()
    )
    (spool / "envelope-1-0.item").write_bytes(b"{}\n" + TEST_ENVELOPE)
    report = bugs / TEST_REPORT
    report.mkdir(parents=True)
    (report / "report.md").write_bytes(TEST_REPORT_TEXT)


def service_handler(
    release: manifest.Manifest, body: bytes, signature: bytes, accepted: set[str]
) -> type[http.server.BaseHTTPRequestHandler]:
    channel = "/" + manifest.channel_key(
        "public", release.platform, release.interface[0]
    )
    updates = {channel: body, f"{channel}.sig": signature}

    class Services(http.server.BaseHTTPRequestHandler):
        def log_message(self, format: str, *args: object) -> None:
            """Keep bodies, keys, and request headers out of check output."""

        def reply(self, status: int, content_type: str, payload: bytes = b"") -> None:
            self.send_response(status)
            self.send_header("Content-Type", content_type)
            self.send_header("Content-Length", str(len(payload)))
            self.end_headers()
            self.wfile.write(payload)

        def do_GET(self) -> None:
            payload = updates.get(self.path)
            if payload is None:
                self.reply(404, "text/plain")
                return
            self.reply(200, "application/octet-stream", payload)

        def do_POST(self) -> None:
            content_type = self.headers.get_content_type()
            payload = self.rfile.read(int(self.headers.get("Content-Length", "0")))
            if self.path == "/batch/" and content_type == "application/json":
                batch = json.loads(payload)
                self.reply(200, "application/json", b"{}")
                if batch.get("api_key") and any(
                    event.get("event") == TEST_EVENT for event in batch.get("batch", [])
                ):
                    accepted.add("PostHog batch (200)")
            elif self.path == "/api/1/envelope/" and (
                content_type == "application/x-sentry-envelope"
                and "sentry_key=package-check" in self.headers.get("X-Sentry-Auth", "")
                and payload == TEST_ENVELOPE
            ):
                self.reply(200, "application/json", b"{}")
                accepted.add("Sentry envelope (200)")
            elif self.path == "/bug-reports" and (
                content_type == "application/zip"
                and self.headers.get("X-Vellum-Commit") == release.sha
                and self.headers.get("X-Vellum-Platform") == release.platform
            ):
                with zipfile.ZipFile(io.BytesIO(payload)) as archive:
                    report = archive.read(f"reports/{TEST_REPORT}/report.md")
                if report == TEST_REPORT_TEXT:
                    self.reply(
                        201,
                        "application/json",
                        json.dumps({"id": TEST_RECEIPT}).encode(),
                    )
                    accepted.add("Worker bug-report upload (201)")
                else:
                    self.reply(400, "text/plain")
            else:
                self.reply(404, "text/plain")

    return Services


def check_services(label: str, data: Path, body: bytes, accepted: set[str]) -> None:
    current = json.loads((data / "update" / "current.json").read_bytes())
    if current.get("accepted") == {
        "serial": SERIAL + 1,
        "sha": COMMIT,
        "manifest": hashlib.sha256(body).hexdigest(),
    }:
        accepted.add("signed update poll (200)")
    expected = {
        "signed update poll (200)",
        "PostHog batch (200)",
        "Sentry envelope (200)",
        "Worker bug-report upload (201)",
    }
    if missing := expected - accepted:
        raise PackageCheckError(f"{label} did not verify {', '.join(sorted(missing))}")
    receipt = data / "telemetry" / "receipts" / f"{TEST_REPORT}.json"
    if (
        not receipt.is_file()
        or json.loads(receipt.read_bytes()).get("id") != TEST_RECEIPT
    ):
        raise PackageCheckError(f"{label} did not save the Worker's receipt")
    print(f"{label} verified {', '.join(sorted(accepted))}")


def run_bootstrap(
    label: str,
    command: list[str],
    env: dict[str, str],
    published: Path,
    data: Path,
    secret_key: minisign.SecretKey,
    body: bytes,
) -> int:
    """Verify the initial install and the running library's traffic independently."""
    handler = partial(QuietReleaseHandler, directory=str(published))
    seed_services(data, data / "bugs")
    # A new serial for the same commit proves the library verified the second manifest,
    # without causing another library download or a swap.
    release = replace(manifest.parse(body), serial=SERIAL + 1)
    body, signature = sign_release(release, secret_key)
    accepted: set[str] = set()
    with (
        serve(handler) as origin,
        serve(service_handler(release, body, signature, accepted)) as services,
    ):
        env = offline(env)
        env.update(
            VELLUM_TEST_UPDATE_ORIGIN=services,
            VELLUM_TEST_UPDATE_PUBLIC_KEY=secret_key.public().file_text(),
            VELLUM_POSTHOG_HOST=services,
            VELLUM_SENTRY_DSN=services.replace("http://", "http://package-check@", 1)
            + "/1",
            VELLUM_WORKER_BASE=services,
        )
        code, lines = run(
            command + ["--update-origin", origin, "--offscreen", "--for", str(RUN_MS)],
            env,
        )
    frames = check_run(label, code, lines)
    if not (data / "update" / "versions" / COMMIT / "manifest.json").is_file():
        raise PackageCheckError(f"{label} did not install release {COMMIT}")
    check_services(label, data, body, accepted)
    return frames


def macos() -> None:
    """Bootstraps the ad-hoc `Vellum.app` from a signed release on loopback."""
    host = swap_check.build_host()
    with tempfile.TemporaryDirectory(prefix="vellum-package-check-") as scratch_name:
        scratch = Path(scratch_name)
        secret_key = minisign.generate()
        key_file = scratch / "public.key"
        key_file.write_text(secret_key.public().file_text(), encoding="utf-8")
        library = phone_build.library(
            target=None,
            crate_type="cdylib",
            release=False,
            env={**os.environ, "VELLUM_COMMIT": COMMIT},
            no_default_features=True,
            features=(SERVICE_FEATURE,),
        )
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
        data = swap_check.NATIVE.data_dir_for_home(home)
        frames = run_bootstrap(
            "the packaged host",
            [str(executable), "--public-key", str(key_file)],
            {**os.environ, "HOME": str(home), "VELLUM_BUGS": str(data / "bugs")},
            published,
            data,
            secret_key,
            body,
        )
        print(f"native-package: {frames} frames after first-launch bootstrap")


def build_windows_artifacts(commit: str) -> tuple[Path, Path, Path]:
    """Cross-builds the `test-hooks` installer and host and the game library for Windows into the workspace's
    `target/windows-package`, and gives their paths."""
    lacking = windows_cross.missing()
    if lacking is not None:
        raise PackageCheckError(lacking)
    target_dir = paths.WORKSPACE / "target" / "windows-package"
    base = ["cargo", "xwin"]
    flags = ["--locked", "--target", windows_cross.TARGET]
    flags += repo_paths.own_target_args(target_dir)
    for setting in windows_cross.check_profile_config():
        flags += ["--config", setting]
    commands = [
        *(
            [*base, "build", *flags, "-p", crate, "--features", "test-hooks"]
            for crate in ("vellum_setup", "vellum_desktop")
        ),
        [
            *[*base, "rustc", *flags, "-p", "vellum_client", "--lib"],
            *["--crate-type", "cdylib", "--no-default-features"],
            "--features",
            SERVICE_FEATURE,
        ],
    ]
    env = windows_cross.environment({**os.environ, "VELLUM_COMMIT": commit})
    with system.file_lock(paths.build_lock()):
        for command in commands:
            if subprocess.run(command, cwd=paths.WORKSPACE, env=env).returncode != 0:
                raise PackageCheckError(f"{' '.join(command[:4])} failed")
    debug = target_dir / windows_cross.TARGET / "debug"
    setup = debug / "vellum_setup.exe"
    host = debug / "vellum_desktop.exe"
    library = debug / release_build.cdylib_name("vellum_client", "win32")
    for file in (setup, host, library):
        if not file.is_file():
            raise PackageCheckError(f"the cross-build left no {file}")
    return setup, host, library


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
        setup, host, library = build_windows_artifacts(COMMIT)
        secret_key = minisign.generate()
        key_file = scratch / "public.key"
        key_file.write_text(secret_key.public().file_text(), encoding="utf-8")
        built = scratch / "built"
        body, signature = stage_build(built, "windows-x64", host, library, secret_key)
        shutil.copy2(setup, built / setup.name)
        package = pack_windows.pack(
            COMMIT,
            built,
            body,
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
            VELLUM_BUGS=windows_path(wine, env, data / "bugs"),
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
                secret_key,
                body,
            )
            # Running it again repairs the install, and `/silent` starts no game.
            library_file = (
                data
                / "update"
                / "versions"
                / COMMIT
                / release_build.library_name("win32")
            )
            broken = (install / "Vellum.exe", library_file)
            for file in broken:
                file.write_bytes(b"damaged")
            with serve(
                partial(QuietReleaseHandler, directory=str(published))
            ) as origin:
                code, lines = run(
                    [str(wine), str(package.installer), "/silent"]
                    + ["--public-key", windows_path(wine, env, key_file)]
                    + ["--data-dir", windows_path(wine, env, data)]
                    + ["--update-origin", origin],
                    offline(env),
                )
            if code != 0 or any(FRAMES_RE.match(line) for line in lines):
                raise PackageCheckError(
                    f"the silent install exited with {code}:\n" + "\n".join(lines)
                )
            for file in broken:
                if file.read_bytes() == b"damaged":
                    raise PackageCheckError(f"the silent install left {file} damaged")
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
