from __future__ import annotations

import json
import plistlib
import sys
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

import pytest

from vellum_tools.publish import history, pack_ios, release
from vellum_tools.publish.store import MemoryStore

from .test_publish_release import (
    MAC,
    SHA as RELEASE_SHA,
    fake_publish_volume as fake_publish_volume,
    make_release,
    push,
)

SHA = "a" * 40


@pytest.fixture
def app(tmp_path: Path) -> Path:
    if sys.platform == "win32":
        pytest.skip("IPA packaging uses POSIX executable permissions")
    app = tmp_path / "Vellum.app"
    assets = app / "assets"
    assets.mkdir(parents=True)
    (assets / "clip.m4a").write_bytes(b"sound")
    executable = app / "Vellum"
    executable.write_bytes(b"binary")
    executable.chmod(0o755)
    (app / "Info.plist").write_bytes(
        plistlib.dumps({"CFBundleIdentifier": pack_ios.BUNDLE_ID})
    )
    return app


def test_archive_keeps_payload_layout_and_executable(app: Path, tmp_path: Path) -> None:
    dest = pack_ios.archive(app, SHA, tmp_path)
    assert dest.name == f"Vellum-{SHA[:12]}.ipa"
    root = "Payload/Vellum.app/"
    with ZipFile(dest) as ipa:
        assert set(ipa.namelist()) == {
            root,
            root + "Info.plist",
            root + "Vellum",
            root + "assets/",
            root + "assets/clip.m4a",
        }
        info = ipa.getinfo(root + "Vellum")
        assert info.compress_type == ZIP_DEFLATED
        assert (info.external_attr >> 16) & 0o755 == 0o755
        assert ipa.read(root + "assets/clip.m4a") == b"sound"


@pytest.mark.parametrize("missing", ["Vellum", "Info.plist", "assets/clip.m4a"])
def test_archive_refuses_an_incomplete_app(
    app: Path, tmp_path: Path, missing: str
) -> None:
    (app / missing).unlink()
    with pytest.raises(pack_ios.PackError):
        pack_ios.archive(app, SHA, tmp_path)


def test_source_lists_only_ios_versions_in_serial_order() -> None:
    def entry(platform: str, serial: int) -> history.Entry:
        return history.Entry(
            serial,
            platform,
            history.INSTALLER,
            SHA,
            "2026-12-19T20:00:00Z",
            None,
            None,
            None,
            f"installers/{platform}/{SHA[:12]}/{serial}/Vellum-{SHA[:12]}.ipa",
            123,
        )

    ios = pack_ios.PLATFORM
    feed = json.loads(
        pack_ios.source(
            [entry(ios, 9), entry("macos-arm64", 11), entry(ios, 10)], "example.com"
        )
    )
    assert feed["identifier"] == "com.playvellum.source"
    (app,) = feed["apps"]
    assert app["bundleIdentifier"] == "com.playvellum"
    assert app["iconURL"] == "https://example.com/altstore-icon.png"
    newest, older = app["versions"]
    assert newest == {
        "version": "1.0.10",
        "buildVersion": "10",
        "date": "2026-12-19T20:00:00Z",
        "downloadURL": f"https://example.com/{entry(ios, 10).installer}",
        "size": 123,
        "minOSVersion": "15.0",
    }
    assert older["version"] == "1.0.9"


def test_macos_installer_and_push_both_publish_ios(tmp_path: Path) -> None:
    store = MemoryStore()
    r: release.Release = make_release(tmp_path)
    builds: list[tuple[str, int]] = []

    def build_ios(
        sha: str, serial: int, tree: Path, out: Path, target: Path
    ) -> pack_ios.Package:
        assert tree == r.root / "tree"
        assert target == r.root / "target"
        builds.append((sha, serial))
        out.mkdir(parents=True)
        ipa = out / f"Vellum-{sha[:12]}.ipa"
        ipa.write_bytes(b"ipa")
        icon = out / pack_ios.ICON_KEY
        icon.write_bytes(b"icon")
        return pack_ios.Package(ipa, icon)

    r.build_ios = build_ios
    push(r, store, installer=True)
    push(r, store)
    assert builds == [(RELEASE_SHA, 1), (RELEASE_SHA, 2)]
    key = f"installers/ios-arm64/{RELEASE_SHA[:12]}/2/Vellum-{RELEASE_SHA[:12]}.ipa"
    latest_key = release.latest_key(pack_ios.PLATFORM)
    body, _, mime, cache_control = store.objects[latest_key]
    assert (mime, cache_control) == ("application/json", "public, max-age=300")
    assert json.loads(body) == {
        "platform": pack_ios.PLATFORM,
        "sha": RELEASE_SHA,
        "serial": 2,
        "installer": key,
    }
    assert store.objects[key][0] == b"ipa"
    assert store.objects[key][2:] == ("application/octet-stream", release.IMMUTABLE)
    entries, _ = history.read(store)
    assert [(entry.platform, entry.serial) for entry in entries] == [
        (pack_ios.PLATFORM, 2),
        (MAC, 2),
        (pack_ios.PLATFORM, 1),
        (MAC, 1),
    ]
    assert entries[0].installer == key and entries[0].installer_size == 3
    assert store.objects[pack_ios.ICON_KEY][2] == "image/png"
    body, _, mime, cache_control = store.objects[pack_ios.SOURCE_KEY]
    assert (mime, cache_control) == ("application/json", "public, max-age=300")
    feed = json.loads(body)
    versions = feed["apps"][0]["versions"]
    assert [v["version"] for v in versions] == ["1.0.2", "1.0.1"]
    assert versions[0]["downloadURL"] == f"https://{pack_ios.PUBLIC_HOST}/{key}"
