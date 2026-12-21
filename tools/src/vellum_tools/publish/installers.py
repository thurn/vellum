"""Bucket paths and cache headers for downloadable installers."""

from __future__ import annotations

import json

from .store import Store

IMMUTABLE = "public, max-age=31536000, immutable"
LATEST_CACHE_CONTROL = "public, max-age=300"


def prefix(platform: str, sha: str, serial: int) -> str:
    return f"installers/{platform}/{sha[:12]}/{serial}/"


def latest_key(platform: str) -> str:
    return f"installers/{platform}/latest.json"


def write_latest(store: Store, platform: str, sha: str, serial: int, key: str) -> None:
    latest = {"platform": platform, "sha": sha, "serial": serial, "installer": key}
    store.put(
        latest_key(platform),
        (json.dumps(latest, indent=2) + "\n").encode(),
        "application/json",
        LATEST_CACHE_CONTROL,
    )
