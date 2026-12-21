"""Build an unsigned device IPA and publish its AltStore Classic and SideStore source."""

from __future__ import annotations

import hashlib
import json
import plistlib
import re
import stat
import subprocess
import sys
import tempfile
import zlib
from collections.abc import Iterable
from dataclasses import dataclass
from pathlib import Path
from zipfile import ZIP_DEFLATED, BadZipFile, ZipFile

from ..client import phone_build
from . import history, installers
from .store import Store

PLATFORM = "ios-arm64"
PUBLIC_HOST = "releases.playvellum.com"
SOURCE_KEY = "altstore.json"
ICON_KEY = "altstore-icon.png"
BUNDLE_ID = "com.playvellum"
MIN_OS_VERSION = "15.0"
ROOT = "Payload/Vellum.app/"


class PackError(Exception):
    """An iOS release could not be packaged."""


@dataclass(frozen=True)
class Package:
    ipa: Path
    icon: Path


def versions(serial: int) -> tuple[str, str]:
    return f"1.0.{serial}", str(serial)


def _run(*args: str) -> str:
    result = subprocess.run(args, capture_output=True, text=True)
    if result.returncode:
        raise PackError(f"{' '.join(args)} failed: {result.stderr.strip()}")
    return result.stdout


def _check_device_app(app: Path) -> None:
    # ARM64 also runs on the simulator. LC_BUILD_VERSION identifies the platform.
    executable = str(app / "Vellum")
    commands = _run("xcrun", "otool", "-hvl", executable)
    if (
        _run("xcrun", "lipo", "-archs", executable).strip() != "arm64"
        or not re.search(r"MH_MAGIC_64\s+ARM64\s+\S+\s+\S+\s+EXECUTE\b", commands)
        or re.findall(r"^\s*platform (\S+)", commands, re.M) != ["IOS"]
        or re.findall(r"^\s*minos (\S+)", commands, re.M) != [MIN_OS_VERSION]
    ):
        raise PackError(f"expected an arm64 device executable for iOS {MIN_OS_VERSION}")
    if "LC_CODE_SIGNATURE" in commands or re.search(r"cryptid\s+[1-9]", commands):
        raise PackError("the executable must be unsigned and unencrypted")
    # The Rust library is linked statically. There is no step to embed or sign
    # third-party libraries, so even an @rpath dependency would need review.
    for name in re.findall(r"^\s*name (.+) \(offset \d+\)", commands, re.M):
        if not name.startswith(("/usr/lib/", "/System/Library/Frameworks/")):
            raise PackError(f"unexpected dynamic dependency: {name}")

    # Exercise signing on the extracted copy only. AltStore supplies the real
    # provisioning profile and certificate when the user installs the IPA.
    _run("codesign", "--sign", "-", "--timestamp=none", str(app))
    _run("codesign", "--verify", "--deep", "--strict", str(app))


def _extract(ipa: ZipFile, scratch: Path) -> Path:
    # AltStore opens the IPA as a ZIP before it can inspect the app. Reading
    # every member also checks its CRC, which listing the archive would skip.
    seen: set[str] = set()
    for item in ipa.infolist():
        name = item.filename
        mode = item.external_attr >> 16
        key = name.removesuffix("/").casefold()
        if (
            (name != "Payload/" and not name.startswith(ROOT))
            or key in seen
            or "\\" in name
            or any(part in ("", ".", "..") for part in key.split("/"))
            or not (stat.S_ISDIR(mode) if item.is_dir() else stat.S_ISREG(mode))
            or item.flag_bits & 1
        ):
            raise PackError(f"unexpected IPA entry: {name}")
        if any(
            part.endswith((".app", ".appex", ".framework", ".dylib"))
            for part in name.removeprefix(ROOT).lower().split("/")
        ):
            raise PackError(f"unexpected embedded code: {name}")
        seen.add(key)
        target = Path(ipa.extract(item, scratch))
        target.chmod(mode & 0o777)

    for entry in (ROOT + "Info.plist", ROOT + "Vellum"):
        if entry not in ipa.namelist():
            raise PackError(f"missing IPA entry: {entry}")
    app = scratch / ROOT
    if not (app / "Vellum").stat().st_mode & stat.S_IXUSR:
        raise PackError("Vellum is not executable in the IPA")
    if (app / "_CodeSignature").exists() or (app / "embedded.mobileprovision").exists():
        raise PackError("unexpected signature or provisioning profile")
    return app


def validate(path: Path, serial: int, assets: Path) -> None:
    """Check the completed release IPA against the feed and the source tree."""
    try:
        with tempfile.TemporaryDirectory() as scratch, ZipFile(path) as ipa:
            app = _extract(ipa, Path(scratch))
            info = plistlib.loads((app / "Info.plist").read_bytes())
            marketing, number = versions(serial)
            expected = {
                "CFBundleIdentifier": BUNDLE_ID,
                "CFBundlePackageType": "APPL",
                "CFBundleExecutable": "Vellum",
                "CFBundleShortVersionString": marketing,
                "CFBundleVersion": number,
                "CFBundleSupportedPlatforms": ["iPhoneOS"],
                "MinimumOSVersion": MIN_OS_VERSION,
                "UIDeviceFamily": [1, 2],
            }
            for field, value in expected.items():
                if not isinstance(info, dict) or info.get(field) != value:
                    raise PackError(f"expected {field} to be {value!r} in the IPA")
            sounds = [p for p in assets.rglob("*") if p.suffix in {".wav", ".m4a"}]
            if not sounds:
                raise PackError(f"no sound assets in {assets}")
            for sound in sounds:
                archived = app / "assets" / sound.relative_to(assets)
                if (
                    not archived.is_file()
                    or archived.read_bytes() != sound.read_bytes()
                ):
                    raise PackError(f"missing or changed sound: {sound.name}")
            _check_device_app(app)
    except (OSError, BadZipFile, zlib.error, plistlib.InvalidFileException) as e:
        raise PackError(f"invalid IPA {path}: {e}") from e


def archive(app: Path, commit: str, out: Path, serial: int, assets: Path) -> Path:
    dest = out / f"Vellum-{commit[:12]}.ipa"
    with tempfile.TemporaryDirectory(dir=out) as staging:
        candidate = Path(staging) / dest.name
        with ZipFile(candidate, "w", compression=ZIP_DEFLATED) as ipa:
            ipa.mkdir("Payload", mode=0o755)
            ipa.write(app, ROOT)
            for path in sorted(app.rglob("*")):
                if path.is_symlink():
                    raise PackError(f"unexpected symlink: {path}")
                ipa.write(path, ROOT + path.relative_to(app).as_posix())
        validate(candidate, serial, assets)
        candidate.replace(dest)
    return dest


def build(
    commit: str, serial: int, tree: Path, out: Path, target_dir: Path | None = None
) -> Package:
    if sys.platform != "darwin":
        raise PackError("building an iOS IPA requires macOS")
    if not re.fullmatch(r"[0-9a-f]{40}", commit) or serial <= 0:
        raise PackError(
            "building an iOS IPA requires a full commit hash and positive serial"
        )
    try:
        app = phone_build.ios_app(
            "iphoneos",
            release=True,
            sign=False,
            commit=commit,
            workspace=tree / "client",
            target_dir=target_dir,
            version=versions(serial),
        )
        info_path = app / "Info.plist"
        info = plistlib.loads(info_path.read_bytes())
        if info.get("CFBundleIdentifier") != BUNDLE_ID:
            raise PackError(f"{app} does not have bundle identifier {BUNDLE_ID}")
        marketing, build_number = versions(serial)
        # Older commits hardcode these fields. Stamp their unsigned bundle too so publishing
        # an older commit gives devices a new version to install.
        if (info.get("CFBundleShortVersionString"), info.get("CFBundleVersion")) != (
            marketing,
            build_number,
        ):
            info["CFBundleShortVersionString"] = marketing
            info["CFBundleVersion"] = build_number
            info_path.write_bytes(plistlib.dumps(info, fmt=plistlib.FMT_BINARY))
        out.mkdir(parents=True, exist_ok=True)
        icon = out / ICON_KEY
        crate = tree / "client" / "crates" / "vellum_client"
        assets = crate / "ios" / "Vellum" / "Assets.xcassets"
        src = assets / "AppIcon.appiconset" / "AppIcon.png"
        if not src.is_file():
            # Older releases only carried the Mac icon.
            src = crate / "macos" / "icon.icns"
        subprocess.run(
            ["sips", "-s", "format", "png", "-Z", "256", str(src), "--out", str(icon)],
            check=True,
            capture_output=True,
            text=True,
        )
        return Package(
            archive(app, commit, out, serial, tree / "data/audio/assets"), icon
        )
    except (
        OSError,
        subprocess.SubprocessError,
        SystemExit,
        plistlib.InvalidFileException,
    ) as e:
        raise PackError(str(e)) from None


def source(entries: Iterable[history.Entry], public_host: str) -> bytes:
    releases = []
    for entry in sorted(entries, key=lambda e: e.serial, reverse=True):
        if (
            entry.platform != PLATFORM
            or entry.kind != history.INSTALLER
            or not entry.installer
            or not entry.built_at
            or entry.installer_size is None
        ):
            continue
        version, build_number = versions(entry.serial)
        releases.append(
            {
                "version": version,
                "buildVersion": build_number,
                "date": entry.built_at,
                "downloadURL": f"https://{public_host}/{entry.installer}",
                "size": entry.installer_size,
                **(
                    {"sha256": entry.installer_sha256} if entry.installer_sha256 else {}
                ),
                "minOSVersion": MIN_OS_VERSION,
            }
        )
    body = {
        "name": "Vellum",
        "identifier": "com.playvellum.source",
        "subtitle": "Vellum releases for iPhone and iPad",
        "website": "https://playvellum.com",
        "apps": [
            {
                "name": "Vellum",
                "bundleIdentifier": BUNDLE_ID,
                "developerName": "Vellum",
                "localizedDescription": "Play Magic: The Gathering against Vellum's AI.",
                "tintColor": "#594C9E",
                "iconURL": f"https://{public_host}/{ICON_KEY}",
                "appPermissions": {"entitlements": [], "privacy": {}},
                "versions": releases,
            }
        ],
    }
    return (json.dumps(body, indent=2) + "\n").encode()


def publish(
    store: Store,
    package: Package,
    desktop: history.Entry,
    public_host: str,
) -> None:
    sha, serial = desktop.commit, desktop.serial
    key = installers.prefix(PLATFORM, sha, serial) + package.ipa.name
    ipa = package.ipa.read_bytes()
    icon = package.icon.read_bytes()
    store.put(key, ipa, "application/octet-stream", installers.IMMUTABLE)
    ios = history.Entry(
        serial,
        PLATFORM,
        history.INSTALLER,
        sha,
        desktop.built_at,
        None,
        None,
        None,
        key,
        len(ipa),
        installer_sha256=hashlib.sha256(ipa).hexdigest(),
    )
    entries = history.write(store, [desktop, ios], replace_existing=True)
    store.put(ICON_KEY, icon, "image/png", installers.LATEST_CACHE_CONTROL)
    store.put(
        SOURCE_KEY,
        source(entries, public_host),
        "application/json",
        installers.LATEST_CACHE_CONTROL,
    )
    installers.write_latest(store, PLATFORM, sha, serial, key)
