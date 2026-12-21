from __future__ import annotations

import hashlib
import json
import plistlib
import sys
from collections.abc import Callable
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


DEVICE = """MH_MAGIC_64 ARM64 ALL 0x00 EXECUTE
cmd LC_BUILD_VERSION
 platform IOS
 minos 15.0
cmd LC_LOAD_DYLIB
 name /usr/lib/libSystem.B.dylib (offset 24)
"""


@pytest.fixture
def app(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    if sys.platform == "win32":
        pytest.skip("IPA packaging uses POSIX executable permissions")
    app: Path = tmp_path / "Vellum.app"
    assets = app / "assets"
    assets.mkdir(parents=True)
    (assets / "clip.m4a").write_bytes(b"sound")
    executable = app / "Vellum"
    executable.write_bytes(b"binary")
    executable.chmod(0o755)
    (app / "Info.plist").write_bytes(
        plistlib.dumps(
            {
                "CFBundleIdentifier": pack_ios.BUNDLE_ID,
                "CFBundleExecutable": "Vellum",
                "CFBundlePackageType": "APPL",
                "CFBundleVersion": "30",
                "CFBundleShortVersionString": "1.0.30",
                "CFBundleSupportedPlatforms": ["iPhoneOS"],
                "MinimumOSVersion": "15.0",
                "UIDeviceFamily": [1, 2],
            }
        )
    )

    def run(*args: str) -> str:
        if args[:2] == ("xcrun", "lipo"):
            return "arm64"
        if args[:2] == ("xcrun", "otool"):
            return DEVICE
        assert args[0] == "codesign"
        target = Path(args[-1])
        assert target != app
        if "--sign" in args:
            (target / "_CodeSignature").mkdir()
        else:
            assert "--verify" in args and (target / "_CodeSignature").is_dir()
        return ""

    monkeypatch.setattr(pack_ios, "_run", run)
    return app


def archive(app: Path) -> Path:
    return pack_ios.archive(app, SHA, app.parent, 30, app / "assets")


def test_archive_keeps_payload_layout_and_executable(app: Path) -> None:
    dest = archive(app)
    assert dest.name == f"Vellum-{SHA[:12]}.ipa"
    root = "Payload/Vellum.app/"
    with ZipFile(dest) as ipa:
        assert set(ipa.namelist()) == {
            "Payload/",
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
def test_archive_refuses_an_incomplete_app(app: Path, missing: str) -> None:
    (app / missing).unlink()
    with pytest.raises(pack_ios.PackError):
        archive(app)


def test_also_accepts_an_implicit_payload_directory(app: Path, tmp_path: Path) -> None:
    original = tmp_path / "original.ipa"
    with ZipFile(archive(app)) as src, ZipFile(original, "w") as dest:
        for entry in src.infolist():
            if entry.filename != "Payload/":
                dest.writestr(entry, src.read(entry))
    pack_ios.validate(original, 30, app / "assets")


@pytest.mark.parametrize(
    "field",
    [
        "CFBundleExecutable",
        "CFBundleIdentifier",
        "CFBundleVersion",
        "CFBundleSupportedPlatforms",
    ],
)
def test_archive_checks_plist(app: Path, field: str) -> None:
    path = app / "Info.plist"
    info = plistlib.loads(path.read_bytes())
    info[field] = "wrong"
    path.write_bytes(plistlib.dumps(info))
    with pytest.raises(pack_ios.PackError, match=field):
        archive(app)
    assert not list(app.parent.glob("*.ipa"))


def test_archive_checks_permissions(app: Path) -> None:
    (app / "Vellum").chmod(0o644)
    with pytest.raises(pack_ios.PackError, match="not executable"):
        archive(app)


def test_archive_rejects_broken_links(app: Path) -> None:
    (app / "link").symlink_to("absent")
    with pytest.raises(pack_ios.PackError, match="symlink"):
        archive(app)


@pytest.mark.parametrize(
    "extra", ["embedded.mobileprovision", "_CodeSignature", "libExample.dylib"]
)
def test_archive_rejects_unexpected_code_and_signatures(app: Path, extra: str) -> None:
    (app / extra).touch()
    with pytest.raises(pack_ios.PackError, match="unexpected"):
        archive(app)


@pytest.mark.parametrize(
    ("change", "error"),
    [
        ("platform IOSSIMULATOR", "device executable"),
        ("cryptid 1", "unencrypted"),
        ("cmd LC_CODE_SIGNATURE", "unsigned"),
        ("name @rpath/missing.dylib (offset 24)", "dependency"),
    ],
)
def test_archive_checks_mach_o(
    app: Path, monkeypatch: pytest.MonkeyPatch, change: str, error: str
) -> None:
    run: Callable[..., str] = pack_ios._run

    def modified(*args: str) -> str:
        if args[:2] == ("xcrun", "otool"):
            return (
                DEVICE.replace("platform IOS", change)
                if change.startswith("platform")
                else DEVICE + change
            )
        return run(*args)

    monkeypatch.setattr(pack_ios, "_run", modified)
    with pytest.raises(pack_ios.PackError, match=error):
        archive(app)


def test_validation_checks_audio_against_checkout(app: Path) -> None:
    ipa = archive(app)
    (app / "assets" / "another.wav").write_bytes(b"another sound")
    with pytest.raises(pack_ios.PackError, match="another.wav"):
        pack_ios.validate(ipa, 30, app / "assets")


def test_validation_checks_member_crc(app: Path, tmp_path: Path) -> None:
    damaged = tmp_path / "damaged.ipa"
    with ZipFile(archive(app)) as src, ZipFile(damaged, "w") as dest:
        for entry in src.infolist():
            dest.writestr(entry, src.read(entry), compress_type=0)
    damaged.write_bytes(damaged.read_bytes().replace(b"binary", b"broken"))
    with pytest.raises(pack_ios.PackError, match="CRC"):
        pack_ios.validate(damaged, 30, app / "assets")


def test_validation_rejects_a_truncated_download(app: Path) -> None:
    ipa = archive(app)
    ipa.write_bytes(ipa.read_bytes()[:-22])
    with pytest.raises(pack_ios.PackError, match="invalid IPA"):
        pack_ios.validate(ipa, 30, app / "assets")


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
        ipa.write_bytes(f"ipa{serial}".encode())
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
    assert store.objects[key][0] == b"ipa2"
    assert store.objects[key][2:] == ("application/octet-stream", release.IMMUTABLE)
    entries, _ = history.read(store)
    assert [(entry.platform, entry.serial) for entry in entries] == [
        (pack_ios.PLATFORM, 2),
        (MAC, 2),
        (pack_ios.PLATFORM, 1),
        (MAC, 1),
    ]
    assert entries[0].installer == key and entries[0].installer_size == 4
    assert store.objects[pack_ios.ICON_KEY][2] == "image/png"
    body, _, mime, cache_control = store.objects[pack_ios.SOURCE_KEY]
    assert (mime, cache_control) == ("application/json", "public, max-age=300")
    feed = json.loads(body)
    versions = feed["apps"][0]["versions"]
    assert [v["version"] for v in versions] == ["1.0.2", "1.0.1"]
    assert [v["sha256"] for v in versions] == [
        hashlib.sha256(data).hexdigest() for data in (b"ipa2", b"ipa1")
    ]
    assert versions[0]["downloadURL"] == f"https://{pack_ios.PUBLIC_HOST}/{key}"
