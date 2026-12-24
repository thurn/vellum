"""Bucket paths and cache headers for downloadable installers."""

from __future__ import annotations

import json

from . import manifest
from .manifest import FileEntry
from .store import Store

IMMUTABLE = "public, max-age=31536000, immutable"
LATEST_CACHE_CONTROL = "public, max-age=300"
MIME: dict[str, str] = {
    "macos-arm64": "application/x-apple-diskimage",
    "linux-x64": "application/vnd.debian.binary-package",
    "windows-x64": "application/vnd.microsoft.portable-executable",
}

# The newest installer of each desktop platform is also kept at one address that never changes,
# because browsers and download scanners judge a file partly by the address it comes from. The
# file itself is stored there, since a redirect would end at a different address every release.
# iOS has none: its installs come from the AltStore feed, which names each version's own file.
DOWNLOADS: dict[str, str] = {
    "macos-arm64": "download/Vellum.dmg",
    "linux-x64": "download/vellum.deb",
    "windows-x64": "download/VellumSetup.exe",
}


def prefix(platform: str, sha: str, serial: int) -> str:
    return f"installers/{platform}/{sha[:12]}/{serial}/"


def latest_key(platform: str) -> str:
    return f"installers/{platform}/latest.json"


def host_key(platform: str) -> str:
    return f"installers/{platform}/host.json"


def upload(
    store: Store, platform: str, sha: str, serial: int, name: str, image: bytes
) -> str:
    """Uploads a desktop installer to its version's own address, which it returns, and to the
    platform's unchanging one, and then names both in `latest.json`."""
    key = prefix(platform, sha, serial) + name
    store.put(key, image, MIME[platform], IMMUTABLE)
    download = DOWNLOADS[platform]
    store.put(download, image, MIME[platform], LATEST_CACHE_CONTROL)
    write_latest(store, platform, sha, serial, key, download)
    return key


def write_latest(
    store: Store,
    platform: str,
    sha: str,
    serial: int,
    key: str,
    download: str | None = None,
) -> None:
    """Records the newest installer in `latest.json`: `key` is that version's own file and
    `download` the unchanging address that holds a copy of it."""
    latest = {"platform": platform, "sha": sha, "serial": serial, "installer": key}
    if download is not None:
        latest["download"] = download
    store.put(
        latest_key(platform),
        (json.dumps(latest, indent=2) + "\n").encode(),
        "application/json",
        LATEST_CACHE_CONTROL,
    )


def read_host(
    store: Store, platform: str
) -> tuple[manifest.HostRelease, list[FileEntry]] | None:
    """The last host recorded in `host.json` and its files, or None before the first offer."""
    found = store.get(host_key(platform))
    if found is None:
        return None
    try:
        raw = json.loads(found[0])
        host = manifest.HostRelease(
            raw["serial"], raw["commit"], tuple(raw["interface"])
        )
        listed = [
            FileEntry(
                f["path"], f["sha256"], f["size"], manifest.HOST_GROUP, f.get("zst")
            )
            for f in raw["files"]
        ]
    except (ValueError, KeyError, TypeError) as e:
        raise ValueError(f"{host_key(platform)} is not a host record: {e!r}") from None
    return host, listed


def write_host(
    store: Store, platform: str, host: manifest.HostRelease, files: list[FileEntry]
) -> None:
    """Records the host offer in `host.json` for later pushes."""
    record = {
        "serial": host.serial,
        "commit": host.commit,
        "interface": list(host.interface),
        "files": [
            {"path": e.path, "sha256": e.sha256, "size": e.size, "zst": e.zst}
            for e in files
        ],
    }
    store.put(
        host_key(platform),
        (json.dumps(record, indent=2) + "\n").encode(),
        "application/json",
        LATEST_CACHE_CONTROL,
    )
