"""The core's module policy, checked against all validated manifests."""

import json
from pathlib import Path

from . import manifest

PATH = "data/modules.json"
FIELDS = ("legacy_built_in", "core", "main_menu", "on_by_default", "switched_off")
LEGACY_DESCRIPTORS: frozenset[str] = frozenset({"commander"})


def unique_fields(pairs: list[tuple[str, object]]) -> dict[str, object]:
    values: dict[str, object] = {}
    for key, value in pairs:
        if key in values:
            raise ValueError(f"duplicate field {key!r}")
        values[key] = value
    return values


def core_ids(root: Path, modules: list[manifest.Module]) -> set[str]:
    """Validate governance policy and return the IDs covered by the core gate."""
    path = root / PATH
    try:
        data = json.loads(
            path.read_text(encoding="utf-8"), object_pairs_hook=unique_fields
        )
    except ValueError as error:
        raise ValueError(f"{path}: {error}") from error
    if not isinstance(data, dict) or data.keys() != set(FIELDS):
        raise ValueError(f"{path}: expected exactly these fields: {', '.join(FIELDS)}")

    entries: dict[str, set[str]] = {}
    for field in FIELDS:
        ids = [
            manifest.validate_id(name, path)
            for name in manifest.strings(data, field, path)
        ]
        entries[field] = set(ids)
        if len(ids) != len(entries[field]):
            raise ValueError(f"{path}: duplicate module ID in {field}")

    if entries["on_by_default"]:
        raise ValueError(f"{path}: on_by_default requires background module support")
    if conflicts := entries["switched_off"] & (entries["core"] | entries["main_menu"]):
        ids = ", ".join(sorted(conflicts))
        raise ValueError(
            f"{path}: switched_off conflicts with core or main_menu for {ids}"
        )

    legacy = entries["legacy_built_in"]
    registered_modes = {item.id for item in modules if item.mode}
    if invalid := (legacy - LEGACY_DESCRIPTORS) | (legacy & registered_modes):
        ids = ", ".join(sorted(invalid))
        raise ValueError(f"{path}: invalid legacy built-in entries: {ids}")
    modes = legacy | registered_modes
    registered = modes | {item.id for item in modules if item.client}
    for field, known in (
        ("core", modes),
        ("main_menu", modes),
        ("switched_off", registered),
    ):
        if unknown := entries[field] - known:
            raise ValueError(
                f"{path}: unsupported {field} entries: {', '.join(sorted(unknown))}"
            )
    return entries["core"]
