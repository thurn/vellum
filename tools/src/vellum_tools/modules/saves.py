"""Validate a module's small decoder fixtures against its Git history."""

from __future__ import annotations

import json
import tomllib
from dataclasses import dataclass
from pathlib import Path, PurePosixPath
from typing import Any

from .. import draft_scope

MAX_SAMPLE_BYTES = 256 * 1024
MAX_VERSION = (1 << 32) - 1
SCHEMA = "schema.toml"
METADATA: frozenset[str] = frozenset({SCHEMA, "breaks.json"})


@dataclass(frozen=True)
class Schema:
    first_version: int
    version: int
    sources: frozenset[str]


@dataclass(frozen=True)
class Sample:
    version: int
    content: str


def version(value: object, path: Path) -> int:
    if (
        not isinstance(value, int)
        or isinstance(value, bool)
        or not 1 <= value <= MAX_VERSION
    ):
        raise ValueError(
            f"{path}: expected an integer save version from 1 to {MAX_VERSION}"
        )
    return value


def parse_schema(path: Path, contents: str) -> Schema:
    data = tomllib.loads(contents)
    if unknown := data.keys() - {"first_version", "version", "migrations", "sources"}:
        raise ValueError(
            f"{path}: unknown save schema fields {', '.join(sorted(unknown))}"
        )
    first = version(data.get("first_version", 1), path)
    current = version(data.get("version"), path)
    if first > current:
        raise ValueError(f"{path}: first_version exceeds version")
    edges = data.get("migrations", [])
    if not isinstance(edges, list):
        raise ValueError(f"{path}: migrations must be an array of version pairs")
    for start, edge in enumerate(edges, first):
        if (
            start >= current
            or not isinstance(edge, list)
            or len(edge) != 2
            or version(edge[0], path) != start
            or version(edge[1], path) != start + 1
        ):
            raise ValueError(
                f"{path}: expected migration {start} to {start + 1} in order through version {current}"
            )
    if first + len(edges) != current:
        missing = first + len(edges)
        raise ValueError(f"{path}: missing migration {missing} to {missing + 1}")

    sources = data.get("sources", [])
    if not isinstance(sources, list) or any(
        not isinstance(item, str) for item in sources
    ):
        raise ValueError(
            f"{path}: sources must be an array of module-relative Rust paths"
        )
    for source in sources:
        relative = PurePosixPath(source)
        if (
            len(relative.parts) < 3
            or relative.parts[0] not in {"rules", "client"}
            or relative.parts[1] != "src"
            or relative.suffix != ".rs"
            or relative.as_posix() != source
            or ".." in relative.parts
            or "\\" in source
            or ":" in source
        ):
            raise ValueError(f"{path}: invalid saved-type source {source!r}")
    if len(set(sources)) != len(sources):
        raise ValueError(f"{path}: duplicate saved-type sources")
    return Schema(first, current, frozenset(sources))


def read_schema(path: Path) -> Schema:
    if not path.is_file():
        raise ValueError(f"{path}: declare the save versions before adding samples")
    try:
        return parse_schema(path, path.read_text(encoding="utf-8"))
    except tomllib.TOMLDecodeError as error:
        raise ValueError(f"{path}: {error}") from error


def json_object(items: list[tuple[str, Any]]) -> dict[str, Any]:
    result = dict(items)
    if len(result) != len(items):
        raise ValueError("duplicate JSON field")
    return result


def invalid_constant(value: str) -> None:
    raise ValueError(f"{value} is not a JSON value")


def read_sample(path: Path, data: bytes, schema: Schema) -> Sample:
    try:
        document = json.loads(
            data.decode("utf-8"),
            object_pairs_hook=json_object,
            parse_constant=invalid_constant,
        )
        content = json.dumps(
            document, sort_keys=True, separators=(",", ":"), allow_nan=False
        )
    except (ValueError, RecursionError) as error:
        raise ValueError(f"{path}: unreadable save sample: {error}") from error
    if not isinstance(document, dict) or ("version" in document) == (
        "formatVersion" in document
    ):
        raise ValueError(
            f"{path}: expected a save object with one version or formatVersion"
        )
    saved = version(document.get("version", document.get("formatVersion")), path)
    if not schema.first_version <= saved <= schema.version:
        raise ValueError(
            f"{path}: sample version {saved} is outside the declared range"
        )
    return Sample(saved, content)


def read_bytes(path: Path) -> bytes:
    if not path.is_file():
        raise ValueError(f"{path}: expected a regular file")
    with path.open("rb") as source:
        data = source.read(MAX_SAMPLE_BYTES + 1)
    if not data or len(data) > MAX_SAMPLE_BYTES:
        raise ValueError(f"{path}: expected 1 to {MAX_SAMPLE_BYTES} bytes")
    return data


def history(directory: Path) -> tuple[Schema | None, dict[Path, Sample]]:
    saves = directory / "saves"
    if not saves.exists():
        return None, {}
    if not saves.is_dir():
        raise ValueError(f"{saves}: expected a directory")
    entries = sorted(saves.iterdir())
    if not entries:
        return None, {}
    schema = read_schema(saves / SCHEMA)
    for source in sorted(schema.sources):
        if not (directory / source).is_file():
            raise ValueError(f"{saves / SCHEMA}: missing saved-type source {source}")
    samples = {
        path: read_sample(path, read_bytes(path), schema)
        for path in entries
        if path.name not in METADATA
    }
    versions = sorted({sample.version for sample in samples.values()})
    for expected, actual in enumerate(versions, schema.first_version):
        if expected != actual:
            raise ValueError(f"{saves}: missing sample for save version {expected}")
    if schema.first_version + len(versions) <= schema.version:
        missing = schema.first_version + len(versions)
        raise ValueError(f"{saves}: missing sample for save version {missing}")
    return schema, samples


def check_change(root: Path, module_id: str, changes: dict[str, str | None]) -> None:
    module = Path("modules") / module_id
    saves = module / "saves"
    declaration = (saves / SCHEMA).as_posix()
    # Git reports both ends of a rename and gives the old blob ID for each prior path.
    for relative, old_blob in changes.items():
        path = PurePosixPath(relative)
        if old_blob is not None and path.is_relative_to(saves.as_posix()):
            if path.parent.as_posix() != saves.as_posix() or path.name not in METADATA:
                raise ValueError(
                    f"{relative}: frozen save sample was changed or removed"
                )

    current, samples = history(root / module)
    previous = current
    if declaration in changes:
        blob = changes[declaration]
        previous = (
            parse_schema(saves / SCHEMA, draft_scope.blobs(root, [blob])[blob])
            if blob is not None
            else None
        )
    if previous is None:
        return
    if (
        current is None
        or current.first_version != previous.first_version
        or current.version < previous.version
    ):
        raise ValueError(f"{declaration}: cannot remove declared save versions")
    changed_sources = changes.keys() & {
        (module / source).as_posix() for source in current.sources | previous.sources
    }
    if not (changed_sources or current != previous):
        return

    new_paths = {root / path for path, old_blob in changes.items() if old_blob is None}
    existing = {
        sample.content for path, sample in samples.items() if path not in new_paths
    }
    if not any(
        path in new_paths
        and sample.version == current.version
        and sample.content not in existing
        for path, sample in samples.items()
    ):
        raise ValueError(
            f"{declaration}: changed saved shape or version requires a new example "
            f"for save version {current.version}"
        )
