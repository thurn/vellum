"""Build an unsigned device IPA and publish its AltStore Classic and SideStore source."""

from __future__ import annotations

import json
import plistlib
import re
import subprocess
import sys
from collections.abc import Iterable
from dataclasses import dataclass
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

from ..client import phone_build
from . import history, installers
from .store import Store

PLATFORM = "ios-arm64"
PUBLIC_HOST = "releases.playvellum.com"
SOURCE_KEY = "altstore.json"
ICON_KEY = "altstore-icon.png"
BUNDLE_ID = "com.playvellum"
MIN_OS_VERSION = "15.0"


class PackError(Exception):
    """An iOS release could not be packaged."""


@dataclass(frozen=True)
class Package:
    ipa: Path
    icon: Path


def versions(serial: int) -> tuple[str, str]:
    return f"1.0.{serial}", str(serial)


def archive(app: Path, commit: str, out: Path) -> Path:
    executable = app / "Vellum"
    if not executable.is_file() or executable.stat().st_mode & 0o111 == 0:
        raise PackError(f"{executable} is missing or lacks executable permissions")
    if not (app / "Info.plist").is_file():
        raise PackError(f"{app} has no Info.plist")
    if not (app / "assets").is_dir() or not any(
        sound.is_file() for sound in (app / "assets").rglob("*")
    ):
        raise PackError(f"{app} has no sound assets")
    if (app / "_CodeSignature").exists() or (app / "embedded.mobileprovision").exists():
        raise PackError(f"{app} contains a code signature or a provisioning profile")

    dest = out / f"Vellum-{commit[:12]}.ipa"
    with ZipFile(dest, "w", compression=ZIP_DEFLATED) as ipa:
        ipa.write(app, "Payload/Vellum.app/")
        for path in sorted(app.rglob("*")):
            ipa.write(path, f"Payload/Vellum.app/{path.relative_to(app).as_posix()}")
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
        src = tree / "client" / "crates" / "vellum_client" / "macos" / "icon.icns"
        subprocess.run(
            ["sips", "-s", "format", "png", "-Z", "256", str(src), "--out", str(icon)],
            check=True,
            capture_output=True,
            text=True,
        )
        return Package(archive(app, commit, out), icon)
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
