"""The core's module policy, checked against all validated manifests."""

import json
import os
import tempfile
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


def read(root: Path, modules: list[manifest.Module]) -> dict[str, list[str]]:
    path = root / PATH
    return parse(path.read_text(encoding="utf-8"), path, modules)


def parse(
    text: str, path: Path, modules: list[manifest.Module]
) -> dict[str, list[str]]:
    """Validate governance policy against the module inventory."""
    try:
        data = json.loads(text, object_pairs_hook=unique_fields)
    except ValueError as error:
        raise ValueError(f"{path}: {error}") from error
    if not isinstance(data, dict) or data.keys() != set(FIELDS):
        raise ValueError(f"{path}: expected exactly these fields: {', '.join(FIELDS)}")

    entries: dict[str, set[str]] = {}
    ordered: dict[str, list[str]] = {}
    for field in FIELDS:
        ids = [
            manifest.validate_id(name, path)
            for name in manifest.strings(data, field, path)
        ]
        entries[field] = set(ids)
        ordered[field] = ids
        if len(ids) != len(entries[field]):
            raise ValueError(f"{path}: duplicate module ID in {field}")

    if entries["on_by_default"]:
        raise ValueError(f"{path}: on_by_default requires background module support")
    if conflicts := entries["switched_off"] & protected(ordered, modules):
        ids = ", ".join(sorted(conflicts))
        raise ValueError(
            f"{path}: switched_off conflicts with core or main_menu for {ids}"
        )

    legacy = entries["legacy_built_in"]
    registered_modes = {item.id for item in modules if item.mode}
    if invalid := (legacy - LEGACY_DESCRIPTORS) | (legacy & registered_modes):
        ids = ", ".join(sorted(invalid))
        raise ValueError(f"{path}: invalid legacy built-in entries: {ids}")
    with_modes = legacy | registered_modes
    registered = with_modes | {item.id for item in modules if item.client}
    mode_ids = legacy | {mode for item in modules for mode in item.mode_ids}
    for field, known in (
        ("core", with_modes),
        ("main_menu", mode_ids),
        ("switched_off", registered),
    ):
        if unknown := entries[field] - known:
            raise ValueError(
                f"{path}: unsupported {field} entries: {', '.join(sorted(unknown))}"
            )
    return ordered


def core_ids(root: Path, modules: list[manifest.Module]) -> set[str]:
    return set(read(root, modules)["core"])


def protected(
    entries: dict[str, list[str]], modules: list[manifest.Module]
) -> set[str]:
    """The modules that can't be switched off: `core`, and those with a mode in
    `main_menu`, which lists mode ids."""
    owners = {mode: item.id for item in modules for mode in item.mode_ids}
    return set(entries["core"]) | {
        owners.get(mode, mode) for mode in entries["main_menu"]
    }


def switchable(
    modules: list[manifest.Module], entries: dict[str, list[str]]
) -> set[str]:
    return {item.id for item in modules if item.mode or item.client} - protected(
        entries, modules
    )


def set_switched_off(
    root: Path, modules: list[manifest.Module], module_id: str, *, off: bool
) -> bool:
    path = root / PATH
    entries = read(root, modules)
    if module_id not in switchable(modules, entries):
        raise ValueError(
            f"{module_id}: expected a registered, unpromoted outside module"
        )
    ids = set(entries["switched_off"])
    if (module_id in ids) == off:
        return False
    entries["switched_off"] = sorted(ids | {module_id} if off else ids - {module_id})
    lines = [f'  "{key}": {json.dumps(entries[key])}' for key in FIELDS]
    with tempfile.NamedTemporaryFile(
        dir=path.parent, mode="w", encoding="utf-8", delete=False
    ) as staged:
        temp = Path(staged.name)
        try:
            staged.write("{\n" + ",\n".join(lines) + "\n}\n")
            staged.close()
            os.chmod(temp, path.stat().st_mode & 0o777)
            os.replace(temp, path)
        finally:
            temp.unlink(missing_ok=True)
    return True
