"""Tests for `vl publish push` and `vl publish installer` multi-platform CLI dispatch."""

from __future__ import annotations

import argparse
import hashlib
import json
import struct
import subprocess
from itertools import chain
from pathlib import Path
from types import SimpleNamespace
from typing import Any, NoReturn

import pytest

from vellum_tools import cache_prune, linux_cross, paths, secrets, windows_cross
from vellum_tools.client import release_build
from vellum_tools.publish import (
    canary,
    cli,
    history,
    manifest,
    minisign,
    pack_ios,
    pack_windows,
    rehearse,
    release,
)
from vellum_tools.publish.store import MemoryStore

SHA = "c" * 40
SHA_2 = "d" * 40
KEY = minisign.SecretKey(b"\x01" * 8, b"\x02" * 32)
ELF: bytes = b"\x7fELF\x02\x01" + bytes(58)


@pytest.fixture(autouse=True)
def fake_publish_volume(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(
        cache_prune.shutil, "disk_usage", lambda _: SimpleNamespace(free=30 * 10**9)
    )
    monkeypatch.setattr(paths, "main_checkout", lambda: None)


class AdvancingGit:
    """Advances `origin/staging` after the first fetch so a multi-platform publish must pin
    every platform to the commit resolved first."""

    def __init__(self) -> None:
        self.head: str = SHA
        self.fetches: int = 0

    def __call__(
        self, command: list[str], cwd: Path
    ) -> subprocess.CompletedProcess[str]:
        out = ""
        if command[:2] == ["git", "fetch"]:
            self.fetches += 1
            if self.fetches > 1:
                self.head = SHA_2
        elif command[:2] == ["git", "rev-parse"]:
            ref = command[-1].removesuffix("^{commit}")
            out = (self.head if ref == "origin/staging" else ref) + "\n"
        elif command[:3] == ["git", "worktree", "add"]:
            tree = Path(command[4])
            (tree / ".git").mkdir(parents=True, exist_ok=True)
        return subprocess.CompletedProcess(command, 0, out, "")


def _build(commit: str, out: Path, **options: Any) -> dict[str, dict[str, Any]]:
    out.mkdir(parents=True, exist_ok=True)
    if options.get("cross_linux"):
        facts = b"VELLUM-FACTS-1:\0" + struct.pack("<II", (2 << 16) | 5, 16)
        (out / "libvellum_game.so").write_bytes(ELF + facts)
        (out / "vellum_desktop").write_bytes(ELF + commit.encode())
        (out / "vellum_linux_launcher").write_bytes(ELF + b"launcher")
        (out / release_build.LINUX_COPYRIGHT).write_bytes(b"notices")
    elif options.get("cross_windows"):
        (out / "vellum_game.dll").write_bytes(b"dll-" + commit.encode())
        (out / "vellum_desktop.exe").write_bytes(b"exe-" + commit.encode())
        (out / "vellum_setup.exe").write_bytes(b"setup-" + commit.encode())
    else:
        (out / "libvellum_game.dylib").write_bytes(b"dylib-" + commit.encode())
        (out / "libvellum_game.dylib.dSYM").mkdir()
        (out / "libvellum_game.dylib.dSYM" / "dwarf").write_bytes(b"dwarf")
    return {}


def _pack_macos(
    commit: str,
    built: Path,
    seed: bytes,
    signature: bytes,
    identity: str,
    notary_profile: str | None,
) -> Path:
    out = built / "package"
    out.mkdir(parents=True, exist_ok=True)
    dmg = out / f"Vellum-{commit[:12]}.dmg"
    dmg.write_bytes(b"dmg-" + commit.encode())
    return dmg


def _build_ios(
    commit: str, serial: int, tree: Path, out: Path, target_dir: Path
) -> pack_ios.Package:
    out.mkdir(parents=True, exist_ok=True)
    ipa = out / f"Vellum-{commit[:12]}.ipa"
    ipa.write_bytes(b"ipa-" + commit.encode())
    icon = out / "icon.png"
    icon.write_bytes(b"png")
    return pack_ios.Package(ipa=ipa, icon=icon)


def _parse(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    release.register(parser.add_subparsers(dest="verb"))
    return parser.parse_args(argv)


def _patch_darwin_fakes(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, git: AdvancingGit
) -> MemoryStore:
    store = MemoryStore()
    real_release: type[release.Release] = release.Release

    def make_release(platform: str, cache: Path) -> release.Release:
        return real_release(
            platform,
            tmp_path,
            runner=git,
            facts=lambda _: ((2, 5), 16),
            sign_library=lambda _built, _identity: None,
            pack=_pack_macos,
            host_files=lambda _packed: [],
            build_ios=_build_ios,
            upload_symbols=lambda *_a: False,
            repo=tmp_path,
        )

    monkeypatch.setattr(release.sys, "platform", "darwin")
    monkeypatch.setattr(release, "Release", make_release)
    monkeypatch.setattr(release_build, "build_release_artifacts", _build)
    monkeypatch.setattr(
        release.symbols_module, "library_debug_file", lambda b, n: b / f"{n}.dSYM"
    )
    monkeypatch.setattr(pack_windows, "pe_imports", lambda _: [])
    monkeypatch.setattr(release, "MemoryStore", lambda: store)
    monkeypatch.setattr(minisign, "generate", lambda: KEY)
    return store


@pytest.mark.parametrize("verb", ["push", "installer"])
def test_default_platform_on_macos_publishes_every_platform_at_same_commit(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, verb: str
) -> None:
    git = AdvancingGit()
    store = _patch_darwin_fakes(tmp_path, monkeypatch, git)

    assert release.command(_parse([verb, "--dry-run"])) == 0

    assert git.fetches == 1
    mac_m = manifest.parse(
        store.objects[manifest.channel_key("public", "macos-arm64", 2)][0]
    )
    linux_m = manifest.parse(
        store.objects[manifest.channel_key("public", "linux-x64", 2)][0]
    )
    windows_m = manifest.parse(
        store.objects[manifest.channel_key("public", "windows-x64", 2)][0]
    )
    assert mac_m.sha == linux_m.sha == windows_m.sha == SHA
    assert store.exists(pack_ios.SOURCE_KEY)
    ios_latest = json.loads(store.objects["installers/ios-arm64/latest.json"][0])
    assert ios_latest["sha"] == SHA
    entries = {e.platform: e for e in history.parse(store.objects["releases.json"][0])}
    assert set(entries) == {"macos-arm64", "ios-arm64", "linux-x64", "windows-x64"}
    assert {e.serial for e in entries.values()} == {1}
    if verb == "installer":
        mac_latest = json.loads(store.objects["installers/macos-arm64/latest.json"][0])
        assert mac_latest["installer"].endswith(".dmg")
    else:
        assert "installers/macos-arm64/latest.json" not in store.objects
    # The public Windows and Linux installers change only with a flag that says so, even when the
    # command names the platform.
    named = [verb, "--dry-run", "--platform", "windows-x64"]
    assert release.command(_parse(named)) == 0
    assert "installers/linux-x64/latest.json" not in store.objects
    assert "installers/windows-x64/latest.json" not in store.objects
    assert "download/VellumSetup.exe" not in store.objects
    if verb == "installer":
        replace = "--replace-public-installer"
        assert release.command(_parse([*named, replace])) == 0
        assert store.exists("download/VellumSetup.exe")
        assert release.command(_parse([verb, "--dry-run", replace])) == 1


def test_an_expired_azure_sign_in_stops_before_any_platform_is_built(
    rehearsal: dict[str, str],
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    def expired(self: pack_windows.Signing) -> None:
        raise pack_windows.PackError("could not obtain Azure Artifact Signing token")

    # The `rehearsal` fixture fails the test if a build starts or the live bucket is opened.
    monkeypatch.setattr(pack_windows.Signing, "__init__", lambda self, *a, **kw: None)
    monkeypatch.setattr(pack_windows.Signing, "check_access", expired)
    assert release.command(_parse(["installer"])) == 1
    assert "Azure Artifact Signing token" in capsys.readouterr().err


def test_default_platform_on_linux_publishes_only_linux(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    store = MemoryStore()
    r = release.Release("linux-x64", tmp_path, runner=AdvancingGit(), repo=tmp_path)
    monkeypatch.setattr(release.sys, "platform", "linux")
    monkeypatch.setattr(release, "Release", lambda platform, cache: r)
    monkeypatch.setattr(release_build, "build_release_artifacts", _build)
    monkeypatch.setattr(release, "MemoryStore", lambda: store)
    monkeypatch.setattr(minisign, "generate", lambda: KEY)

    assert release.command(_parse(["installer", "--dry-run"])) == 0

    assert manifest.channel_key("public", "linux-x64", 2) in store.objects
    assert manifest.channel_key("public", "macos-arm64", 2) not in store.objects
    assert not store.exists(pack_ios.SOURCE_KEY)


def test_explicit_single_platform_publishes_only_that_platform(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    git = AdvancingGit()
    store = _patch_darwin_fakes(tmp_path, monkeypatch, git)

    assert (
        release.command(_parse(["installer", "--platform", "linux-x64", "--dry-run"]))
        == 0
    )

    assert manifest.channel_key("public", "linux-x64", 2) in store.objects
    assert manifest.channel_key("public", "macos-arm64", 2) not in store.objects
    assert not store.exists(pack_ios.SOURCE_KEY)


def test_unsupported_host_refuses_default_all(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setattr(release.sys, "platform", "win32")
    assert release.command(_parse(["installer", "--dry-run"])) == 1
    assert "cannot publish from win32" in capsys.readouterr().err


def test_next_serial_shares_one_sequence_across_platforms_and_reuses_same_commit() -> (
    None
):
    store: MemoryStore = MemoryStore()
    old_sha = "1" * 40
    new_sha = "2" * 40
    next_sha = "3" * 40

    def seed(platform: str, serial: int, sha: str) -> manifest.Manifest:
        m = manifest.Manifest(
            format=manifest.FORMAT,
            serial=serial,
            sha=sha,
            built_at="2026-12-21T17:39:11Z",
            platform=platform,
            interface=(2, 16),
            save_format=21,
            files=(),
        )
        store.put(
            manifest.channel_key("public", platform, 2),
            manifest.to_bytes(m),
            "application/json",
            "",
        )
        return m

    mac_31 = seed("macos-arm64", 31, old_sha)
    linux_1 = seed("linux-x64", 1, old_sha)

    # A new commit advances past the global maximum (31 -> 32) on macOS.
    assert (
        history.next_serial(store, "public", "macos-arm64", new_sha, {2: mac_31}) == 32
    )

    # Once macOS publishes new_sha as serial 32, Linux and Windows reuse 32 for new_sha.
    mac_32 = seed("macos-arm64", 32, new_sha)
    assert (
        history.next_serial(store, "public", "linux-x64", new_sha, {2: linux_1}) == 32
    )
    assert history.next_serial(store, "public", "windows-x64", new_sha, {}) == 32

    # Publishing a different commit on Windows advances to 33.
    assert history.next_serial(store, "public", "windows-x64", next_sha, {}) == 33

    # Re-publishing new_sha on macOS never reuses macOS's own serial 32.
    assert (
        history.next_serial(store, "public", "macos-arm64", new_sha, {2: mac_32}) == 33
    )


def _rehearse(*arguments: str) -> int:
    parser = argparse.ArgumentParser()
    cli.register(parser.add_subparsers())
    args = parser.parse_args(["publish", "rehearse", *arguments])
    return args.func(args)


@pytest.fixture
def rehearsal(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> dict[str, str]:
    config: dict[str, str] = {
        "manifest_key_path": "test.key",
        "apple_identity": "test-identity",
        "apple_notary_profile": "test-profile",
        **{
            key: "configured"
            for key in chain(
                cli.R2_KEYS, release.symbols_module.KEYS, pack_windows.SECRETS_KEYS
            )
        },
    }

    def forbidden(*args: Any, **kwargs: Any) -> NoReturn:
        raise AssertionError(f"unexpected publication or build: {args!r}")

    for module, name in (
        (cli, "open_store"),
        (release, "publish"),
        (canary, "run_for"),
        (release.page, "publish_page"),
        (release.symbols_module, "upload_symbols"),
        (pack_ios, "publish"),
        (release_build, "build_release_artifacts"),
    ):
        monkeypatch.setattr(module, name, forbidden)
    monkeypatch.setattr(paths, "cache_root", lambda: tmp_path)
    monkeypatch.setattr(secrets, "load", lambda: secrets.fake(config))
    monkeypatch.setattr(release, "secret_key", lambda _: KEY)
    monkeypatch.setattr(release.sys, "platform", "darwin")
    monkeypatch.setattr(linux_cross, "missing", lambda: None)
    monkeypatch.setattr(windows_cross, "missing", lambda: None)
    icon = tmp_path / "icon.png"
    icon.write_bytes(b"\x89PNG\r\n\x1a\n")
    monkeypatch.setattr(release_build, "LINUX_ICON", icon)

    def run(command: list[str], cwd: Path) -> subprocess.CompletedProcess[str]:
        if command[:2] == ["git", "show"]:
            assert command[2] == f"{SHA}:{rehearse.KEY_SOURCE}"
            out = (
                f'pub const RELEASE_PUBLIC_KEYS: &[&str] = &["{KEY.public().line()}"];'
            )
        elif command[:2] == ["git", "rev-parse"]:
            out = SHA
        elif command[0] in ("security", "xcrun"):
            out = "test-identity"
        else:
            assert command[:2] != ["git", "fetch"]
            return AdvancingGit()(command, cwd)
        return subprocess.CompletedProcess(command, 0, out, "")

    def sign(built: Path, identity: str) -> None:
        assert identity == "test-identity"
        path = built / "libvellum_game.dylib"
        path.write_bytes(path.read_bytes() + b"signed")

    def pack(
        commit: str,
        built: Path,
        body: bytes,
        signature: bytes,
        identity: str,
        profile: str | None,
    ) -> Path:
        assert (identity, profile) == ("test-identity", "test-profile")
        minisign.verify(KEY.public(), body, signature)
        package = built.parent / "package"
        (package / "Vellum.app").mkdir(parents=True)
        (package / "Vellum.app" / "host").write_bytes(b"signed host")
        dmg = package / "Vellum.dmg"
        dmg.write_bytes(b"signed dmg")
        return dmg

    def reject_symbols(commit: str, files: list[Path], have: secrets.Secrets) -> bool:
        raise AssertionError("a rehearsal tried to upload symbols")

    def reject_ios(
        commit: str, serial: int, tree: Path, out: Path, target: Path
    ) -> pack_ios.Package:
        raise AssertionError("a desktop rehearsal tried to build iOS")

    original: type[release.Release] = release.Release

    def make_release(platform: str, cache: Path) -> release.Release:
        return original(
            platform,
            tmp_path,
            runner=run,
            repo=tmp_path,
            sign_library=sign,
            pack=pack,
            upload_symbols=reject_symbols,
            build_ios=reject_ios,
        )

    monkeypatch.setattr(release, "Release", make_release)
    return config


def test_rehearsal_checks_only_selected_targets_and_requires_real_keys(
    rehearsal: dict[str, str],
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    del rehearsal["azure_profile"]
    assert _rehearse("--check") == 1
    output = capsys.readouterr()
    assert "azure_profile" in output.err
    assert "macos-arm64: ready" in output.out and "linux-x64: ready" in output.out
    assert _rehearse("--check", "--platform", "windows-x64") == 1
    assert _rehearse("--check", "--platform", "linux-x64") == 0
    rehearsal["apple_identity"] = "-"
    assert _rehearse("--check", "--platform", "macos-arm64") == 1
    monkeypatch.setattr(release, "secret_key", lambda _: minisign.generate())
    assert _rehearse("--check", "--platform", "linux-x64") == 1
    assert "embedded release key" in capsys.readouterr().err


def test_signed_rehearsal_keeps_all_three_channels_local(
    rehearsal: dict[str, str],
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    verified: set[str] = set()

    def build(commit: str, out: Path, **options: Any) -> dict[str, dict[str, Any]]:
        assert commit == SHA
        if options["cross_linux"]:
            return _build(commit, out, **options)
        platform = "win32" if options["cross_windows"] else "darwin"
        out.mkdir(parents=True)
        (out / release_build.host_name(platform)).write_bytes(b"host")
        if platform == "win32":
            (out / "vellum_setup.exe").write_bytes(b"setup")
        (out / release_build.library_name(platform)).write_bytes(
            b"VELLUM-FACTS-1:\0" + struct.pack("<II", (2 << 16) | 5, 16)
        )
        return {}

    def sign(self: pack_windows.Signing, path: Path) -> None:
        path.write_bytes(path.read_bytes() + b"signed")

    def verify(self: pack_windows.Signing, path: Path) -> None:
        assert path.read_bytes().endswith(b"signed")
        verified.add(path.name)

    monkeypatch.setattr(release_build, "build_release_artifacts", build)
    monkeypatch.setattr(pack_windows, "pe_imports", lambda _: [])
    monkeypatch.setattr(pack_windows.Signing, "__init__", lambda self, *a, **kw: None)
    monkeypatch.setattr(pack_windows.Signing, "check_access", lambda self: None)
    monkeypatch.setattr(pack_windows.Signing, "sign", sign)
    monkeypatch.setattr(pack_windows.Signing, "verify", verify)
    assert _rehearse() == 0
    assert verified == {"vellum_game.dll", "Vellum.exe", "VellumSetup.exe"}
    for platform in manifest.PLATFORMS:
        directory = tmp_path / "publish" / platform / "rehearse" / "package"
        channel = directory / manifest.channel_key("public", platform, 2)
        body = channel.read_bytes()
        minisign.verify(KEY.public(), body, Path(f"{channel}.sig").read_bytes())
        parsed = manifest.parse(body)
        assert parsed.sha == SHA and parsed.host is not None
        for entry in parsed.files:
            data = (directory / "files" / entry.sha256).read_bytes()
            assert hashlib.sha256(data).hexdigest() == entry.sha256
            if entry.path.endswith((".dylib", ".dll")):
                assert data.endswith(b"signed")
        if platform == "linux-x64":
            deb = next(directory.glob("*.deb"))
            minisign.verify(
                KEY.public(), deb.read_bytes(), deb.with_suffix(".deb.sig").read_bytes()
            )
