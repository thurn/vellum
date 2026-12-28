"""The films `just client spec --film` has finished, so that a retry after an interruption draws
only the missing ones.

A finished film is kept as a record beside the pictures, in `$VELLUM_CACHE/b3d/out`, named by a
digest of what decides its pixels: the recording's messages, the `just client film` arguments
(recording, seat, layout and frame count) and the renderer's inputs (`renderer_digest`). The
record holds what the film printed and the digest of its picture, so a picture that is gone or
was only partly written is drawn again. A film that failed is not recorded.
"""

from __future__ import annotations

import hashlib
import json
import os
import sys
from collections.abc import Callable, Iterator
from pathlib import Path

from .. import paths as repo_paths
from . import pack, paths

# The directories, from the repository's root, whose files the renderer is built from or reads.
RENDERER_SOURCES = ("client", "data", "engine/crates", "modules")
# The environment variables that change what the renderer reads.
RENDERER_DIRECTORIES = ("VELLUM_CLIENT_DATA", "VELLUM_CLIENT_SCANS")
BUILT = {"target", "__pycache__", ".git"}


def _files(root: Path) -> Iterator[Path]:
    for directory, subdirectories, names in os.walk(root):
        subdirectories[:] = sorted(set(subdirectories) - BUILT)
        for name in sorted(names):
            yield Path(directory) / name


def _scans() -> Path:
    """Where the renderer looks for card scans, as `vellum_host::assets::Scans::app` does."""
    named = os.environ.get("VELLUM_CLIENT_SCANS")
    if named:
        return Path(named) / "art"
    if sys.platform == "win32":
        base = Path(os.environ.get("LOCALAPPDATA", ""))
    elif sys.platform == "darwin":
        base = Path.home() / "Library" / "Caches"
    else:
        base = Path(os.environ.get("XDG_CACHE_HOME") or Path.home() / ".cache")
    return base / "com.playvellum" / "art"


def renderer_digest(root: Path = repo_paths.REPO) -> str:
    """A digest of the renderer's sources and data, and of which card scans it has."""
    digest = hashlib.sha256()

    def add(*parts: str) -> None:
        digest.update(("\0".join(parts) + "\0").encode())

    sources = [root / name for name in RENDERER_SOURCES]
    sources += [Path(v) for name in RENDERER_DIRECTORIES if (v := os.environ.get(name))]
    for source in sources:
        for file in _files(source):
            add(file.relative_to(source).as_posix(), _sha256(file) or "")
    # A scan's name identifies its picture, and there are too many to read.
    for file in _files(_scans()):
        add(file.name, str(file.stat().st_size))
    return digest.hexdigest()


def _sha256(file: Path) -> str | None:
    try:
        with file.open("rb") as stream:
            return hashlib.file_digest(stream, "sha256").hexdigest()
    except OSError:
        return None


def recording_digests(pack_file: Path) -> dict[str, str]:
    """A digest of each recording's messages, from both seats. A recording that could not be
    recorded has none."""
    digests: dict[str, str] = {}
    entries = pack.read(pack_file.read_bytes())
    failed = {entry.name for entry in entries if entry.deflated is None}
    for name in {entry.name for entry in entries} - failed:
        digest = hashlib.sha256()
        for entry in entries:
            if entry.name == name and entry.deflated is not None:
                digest.update(f"{entry.seat} {len(entry.deflated)} ".encode())
                digest.update(entry.deflated)
        digests[name] = digest.hexdigest()
    return digests


class Films:
    def __init__(self, recordings: dict[str, str], renderer: str) -> None:
        self.recordings = recordings
        self.renderer = renderer

    def draw(
        self, arguments: list[str], run: Callable[[list[str]], tuple[int, str]]
    ) -> tuple[int, str]:
        """What `run(arguments)` returns for the film `arguments`, or returned when it last
        drew the same picture. `arguments` are `film <recording> ...`."""
        recording = self.recordings.get(arguments[1])
        if recording is None:
            return run(arguments)
        key = json.dumps([recording, self.renderer, arguments])
        name = hashlib.sha256(key.encode()).hexdigest()
        record = paths.cache() / "out" / f"spec-{name}.json"
        try:
            kept = json.loads(record.read_text(encoding="utf-8"))
            if _sha256(Path(kept["png"])) == kept["sha256"]:
                return 0, kept["text"]
        except (OSError, ValueError, KeyError):
            pass
        code, text = run(arguments)
        pictures = [
            line.removeprefix("wrote ").split(" (")[0]
            for line in text.splitlines()
            if line.startswith("wrote ")
        ]
        if code == 0 and pictures and (sha256 := _sha256(Path(pictures[-1]))):
            record.parent.mkdir(parents=True, exist_ok=True)
            partial = record.with_name(f"{record.name}.{os.getpid()}.tmp")
            kept = {"png": pictures[-1], "sha256": sha256, "text": text}
            partial.write_text(json.dumps(kept), encoding="utf-8")
            os.replace(partial, record)
        return code, text
