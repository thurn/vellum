"""Tests for `vl publish push` and `vl publish installer` multi-platform CLI dispatch."""

from __future__ import annotations

import argparse
import json
import struct
import subprocess
from pathlib import Path
from types import SimpleNamespace
from typing import Any

import pytest

from vellum_tools import cache_prune, paths
from vellum_tools.client import release_build
from vellum_tools.publish import (
    history,
    manifest,
    minisign,
    pack_ios,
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
    monkeypatch.setattr(release, "MemoryStore", lambda: store)
    monkeypatch.setattr(minisign, "generate", lambda: KEY)
    return store


@pytest.mark.parametrize("verb", ["push", "installer"])
def test_default_platform_on_macos_publishes_macos_ios_and_linux_at_same_commit(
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
    assert mac_m.sha == linux_m.sha == SHA
    assert store.exists(pack_ios.SOURCE_KEY)
    ios_latest = json.loads(store.objects["installers/ios-arm64/latest.json"][0])
    assert ios_latest["sha"] == SHA
    entries = {e.platform: e for e in history.parse(store.objects["releases.json"][0])}
    assert set(entries) == {"macos-arm64", "ios-arm64", "linux-x64"}
    assert mac_m.serial == linux_m.serial == ios_latest["serial"] == 1
    assert {e.serial for e in entries.values()} == {1}
    if verb == "installer":
        mac_latest = json.loads(store.objects["installers/macos-arm64/latest.json"][0])
        linux_latest = json.loads(store.objects["installers/linux-x64/latest.json"][0])
        assert mac_latest["installer"].endswith(".dmg")
        assert linux_latest["installer"].endswith(".deb")
    else:
        assert "installers/macos-arm64/latest.json" not in store.objects
        assert "installers/linux-x64/latest.json" not in store.objects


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
    assert "installers/linux-x64/latest.json" in store.objects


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
