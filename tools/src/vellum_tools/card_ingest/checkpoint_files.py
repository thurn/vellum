"""Crash recovery for ingest. A private hard link proves which files we created, even
if the process died between publishing a complete file and saving its next checkpoint.
"""

from __future__ import annotations

import hashlib
import json
import os
import re
import tempfile
import uuid
from pathlib import Path
from typing import cast

from .. import paths
from . import checkpoint_inputs as inputs
from .steps import build

# Raise it when a saved stage would mean something else than it did. Version 2 keeps the cards'
# debts apart from their failures.
VERSION = 2


def safe(path: Path) -> Path:
    if path.is_symlink() or path.resolve() != path.absolute():
        raise ValueError(f"unsafe checkpoint path: {path}")
    return path


def read(path: Path) -> dict[str, object]:
    packet = json.loads(safe(path).read_text(encoding="utf-8"))
    if (
        not isinstance(packet, dict)
        or type(packet.get("version")) is not int
        or packet.get("version") != VERSION
    ):
        raise ValueError(f"invalid checkpoint version in {path}")
    data = packet.get("data")
    if not isinstance(data, dict) or packet.get("sha256") != inputs.digest(data):
        raise ValueError(f"damaged checkpoint in {path}")
    return cast(dict[str, object], data)


def save(path: Path, data: dict[str, object]) -> None:
    packet = {"version": VERSION, "sha256": inputs.digest(data), "data": data}
    safe(path)
    fd, name = tempfile.mkstemp(dir=path.parent)
    temp = Path(name)
    try:
        with os.fdopen(fd, "wb") as stream:
            stream.write(json.dumps(packet, allow_nan=False).encode())
            stream.flush()
            os.fsync(stream.fileno())
        temp.replace(path)
    finally:
        temp.unlink(missing_ok=True)


def hidden(path: Path) -> Path:
    return path.with_name(path.name + build.HIDDEN)


class Files:
    def __init__(self, directory: Path, cards: Path, commit: str) -> None:
        self.root: Path = safe(cards.absolute())
        self.root.relative_to(paths.REPO)
        self.commit = commit
        self.journal: Path = directory / f"active-{inputs.digest(str(self.root))}.json"
        self.anchor: Path = paths.REPO / "target" / f"ingest-{uuid.uuid4().hex}"
        self.entries: dict[Path, tuple[Path, str]] = {}

    def location(self, relative: str) -> Path:
        if not re.fullmatch(r"[a-zA-Z0-9_]+/[a-zA-Z0-9_]+/[a-zA-Z0-9_]+\.rs", relative):
            raise ValueError(f"unsafe card path: {relative}")
        return safe(self.root / relative)

    def recover(self) -> None:
        if safe(self.journal).exists():
            data = read(self.journal)
            directory = data.get("directory")
            rows = data.get("files")
            if (
                not isinstance(directory, str)
                or not re.fullmatch("ingest-[0-9a-f]{32}", directory)
                or not isinstance(rows, dict)
                or data.get("root") != str(self.root)
            ):
                raise ValueError("invalid ingest recovery journal")
            self.anchor = safe(paths.REPO / "target" / directory)
            for index, (name, checksum) in enumerate(rows.items()):
                if not isinstance(checksum, str) or not re.fullmatch(
                    "[0-9a-f]{64}", checksum
                ):
                    raise ValueError("invalid journal digest")
                self.entries[self.location(name)] = (self.anchor / str(index), checksum)
            inputs.clean(self.commit, self.paths())
            tracked = {
                paths.REPO / os.fsdecode(name)
                for name in inputs.git("ls-files", "-z").split(b"\0")
                if name
            }
            if self.paths() & tracked:
                raise ValueError("a temporary card path is now tracked by Git")
            self.finish(set())
            self.anchor = paths.REPO / "target" / f"ingest-{uuid.uuid4().hex}"
        inputs.clean(self.commit, set())

    def paths(self) -> set[Path]:
        return {p for path in self.entries for p in (path, hidden(path))}

    def publish(self, drafts: dict[Path, str]) -> None:
        rows: dict[str, str] = {}
        for path, text in drafts.items():
            relative = path.relative_to(self.root).as_posix()
            self.location(relative)
            if path.exists() or safe(hidden(path)).exists():
                raise ValueError(f"card file collision: {path}")
            rows[relative] = hashlib.sha256(text.encode()).hexdigest()
        safe(self.anchor).mkdir(parents=True)
        save(
            self.journal,
            {"root": str(self.root), "directory": self.anchor.name, "files": rows},
        )
        for index, (path, text) in enumerate(drafts.items()):
            anchor = self.anchor / str(index)
            self.entries[path] = (anchor, rows[path.relative_to(self.root).as_posix()])
            with anchor.open("xb") as stream:
                stream.write(text.encode())
            path.parent.mkdir(parents=True, exist_ok=True)
            safe(path).hardlink_to(anchor)

    def present(self, path: Path) -> bool:
        original = path if path in self.entries else path.with_suffix("")
        if original not in self.entries:
            raise ValueError(f"unowned card file: {path}")
        if not safe(path).exists():
            return False
        anchor, checksum = self.entries[original]
        if (
            not safe(anchor).is_file()
            or not path.samefile(anchor)
            or inputs.contents(path) != checksum
        ):
            raise ValueError(f"refusing to remove changed or unowned card: {path}")
        return True

    def finish(self, keep: set[Path]) -> None:
        """Drop the journal only after cleanup. A crash from then on leaves published files."""
        conflicts: list[str] = []
        for path in self.paths():
            try:
                if self.present(path):
                    if path not in keep:
                        path.unlink()
                        if not any(path.parent.iterdir()):
                            path.parent.rmdir()
                elif path in keep:
                    raise ValueError(f"missing verified card: {path}")
            except (ValueError, OSError) as error:
                conflicts.append(str(error))
        if conflicts:
            raise ValueError("; ".join(conflicts))
        self.journal.unlink(missing_ok=True)
        for anchor, _ in self.entries.values():
            safe(anchor).unlink(missing_ok=True)
        if self.anchor.exists():
            self.anchor.rmdir()
        self.entries.clear()
