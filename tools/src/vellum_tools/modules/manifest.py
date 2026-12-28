"""Read a module's registration and validate the paths Cargo will use."""

from __future__ import annotations

import re
import tomllib
from dataclasses import dataclass
from pathlib import Path, PureWindowsPath
from typing import Any

ROLES = ("rules", "client")
PLATFORMS: frozenset[str] = frozenset({"android", "ios", "linux", "macos", "windows"})
RESERVED: frozenset[str] = frozenset({"constructed", "registry"})
ID: re.Pattern[str] = re.compile(r"[a-z][a-z0-9]*(?:-[a-z0-9]+)*")
FIELDS: frozenset[str] = frozenset(
    {"id", "title", "authors", "kind", "modes", "menu", "needs", "platforms", "client"}
)
DEPENDENCIES = ("dependencies", "dev-dependencies", "build-dependencies")
API_PATHS: dict[str, str] = {
    "vellum_module": "engine/crates/vellum_module",
    "vellum_module_testing": "engine/crates/vellum_module_testing",
    "vellum_module_client": "client/crates/vellum_module_client",
    "vellum_module_client_testing": "client/crates/vellum_module_client_testing",
}


def validate_id(value: object, path: Path) -> str:
    if not isinstance(value, str) or not ID.fullmatch(value):
        raise ValueError(f"{path}: invalid module id {value!r}")
    if value in RESERVED:
        raise ValueError(f"{path}: reserved module id {value!r}")
    return value


def package_name(module_id: str, role: str) -> str:
    return f"vellum_module_{module_id.replace('-', '_')}_{role}"


def table(path: Path) -> dict[str, Any]:
    if not path.is_file():
        raise ValueError(f"{path}: missing manifest")
    try:
        return tomllib.loads(path.read_text(encoding="utf-8"))
    except ValueError as error:
        raise ValueError(f"{path}: {error}") from error


def strings(data: dict[str, Any], key: str, path: Path) -> list[str]:
    values = data.get(key, [])
    if not isinstance(values, list) or any(not isinstance(v, str) for v in values):
        raise ValueError(f"{path}: {key} must be an array of strings")
    return values


@dataclass(frozen=True)
class Module:
    id: str
    roles: tuple[str, ...]
    platforms: tuple[str, ...]
    mode: bool
    client: bool

    def registers(self, role: str) -> bool:
        return self.mode if role == "rules" else self.client


def read_module(directory: Path, module_id: str, data: dict[str, Any]) -> Module:
    path = directory / "module.toml"
    if module_id != directory.name:
        raise ValueError(
            f"{path}: id {module_id!r} must match directory {directory.name!r}"
        )
    if unknown := sorted(data.keys() - FIELDS):
        raise ValueError(f"{path}: unknown manifest fields {', '.join(unknown)}")
    kinds = strings(data, "kind", path)
    if kinds not in ([], ["mode"]):
        raise ValueError(f"{path}: unsupported module kind {kinds!r}")
    if strings(data, "needs", path):
        raise ValueError(f"{path}: needs must be empty")
    if strings(data, "modes", path) or data.get("menu", "") != "":
        raise ValueError(f"{path}: add-on modes and custom menus are unsupported")
    if "title" in data and (
        not isinstance(data["title"], str) or not ID.fullmatch(data["title"])
    ):
        raise ValueError(f"{path}: title must be a message id")
    strings(data, "authors", path)
    platforms = strings(data, "platforms", path)
    if unsupported := sorted(set(platforms) - PLATFORMS):
        raise ValueError(f"{path}: unsupported targets {', '.join(unsupported)}")
    if len(set(platforms)) != len(platforms):
        raise ValueError(f"{path}: duplicate targets in platforms")
    client = data.get("client", False)
    if not isinstance(client, bool):
        raise ValueError(f"{path}: client must be a boolean")
    for role in ROLES:
        crate = directory / role
        if crate.exists() and not crate.is_dir():
            raise ValueError(f"{crate}: expected a crate directory")
    roles = tuple(role for role in ROLES if (directory / role).is_dir())
    if not roles:
        raise ValueError(f"{path}: expected a rules crate, a client crate, or both")
    if kinds and "rules" not in roles:
        raise ValueError(f"{path}: a mode requires a rules crate")
    if client and "client" not in roles:
        raise ValueError(f"{path}: client registration requires a client crate")
    return Module(module_id, roles, tuple(sorted(platforms)), bool(kinds), client)


def validate_tree(directory: Path) -> None:
    if directory.is_symlink() or directory.is_junction():
        raise ValueError(f"{directory}: symlinks and junctions are not allowed")
    for parent, dirs, files in directory.walk(on_error=_raise_walk_error):
        for name in sorted(dirs + files):
            path = parent / name
            if path.is_symlink() or path.is_junction():
                raise ValueError(f"{path}: symlinks and junctions are not allowed")
            if name.casefold() in {
                "agents.md",
                "claude.md",
                "skill.md",
                ".agents",
                ".cargo",
            }:
                raise ValueError(
                    f"{path}: module instructions and Cargo configuration are not allowed"
                )
            if name.casefold() == "build.rs":
                raise ValueError(f"{path}: a module cannot supply its own build script")


def _raise_walk_error(error: OSError) -> None:
    raise error


def relative_path(base: Path, value: object, manifest: Path) -> Path:
    if (
        not isinstance(value, str)
        or not value
        or Path(value).is_absolute()
        or PureWindowsPath(value).drive
        or "\\" in value
    ):
        raise ValueError(f"{manifest}: invalid local path {value!r}")
    return (base / value).resolve()


def validate_sources(crate: Path, data: dict[str, Any], manifest: Path) -> None:
    package = data.get("package", {})
    if "build" in package and package["build"] is not False:
        raise ValueError(f"{manifest}: a module cannot supply its own build script")
    if "workspace" in package:
        raise ValueError(f"{manifest}: a module inherits the repository workspace")

    library = data.get("lib", {})
    if not isinstance(library, dict):
        raise ValueError(f"{manifest}: expected a lib table")
    targets = [library]
    for kind in ("bin", "example", "test", "bench"):
        declared = data.get(kind, [])
        if not isinstance(declared, list) or any(
            not isinstance(t, dict) for t in declared
        ):
            raise ValueError(f"{manifest}: expected an array of {kind} tables")
        targets.extend(declared)
    module = crate.parent.resolve()
    client = module / "client"
    for target in targets:
        if "path" not in target:
            continue
        source = relative_path(crate, target["path"], manifest)
        if (
            not source.is_relative_to(module)
            or (crate.name == "rules" and source.is_relative_to(client))
            or not source.is_file()
        ):
            raise ValueError(
                f"{manifest}: invalid local source path {target['path']!r}"
            )
    if "path" not in library and not (crate / "src/lib.rs").is_file():
        raise ValueError(f"{manifest}: missing src/lib.rs")


def dependency_tables(
    data: dict[str, Any], manifest: Path
) -> list[tuple[str, dict[str, Any]]]:
    targets = data.get("target", {})
    if not isinstance(targets, dict):
        raise ValueError(f"{manifest}: expected a target table")
    result: list[tuple[str, dict[str, Any]]] = []
    for scope in (data, *targets.values()):
        if not isinstance(scope, dict):
            raise ValueError(f"{manifest}: expected a target configuration table")
        for kind in DEPENDENCIES:
            entries = scope.get(kind, {})
            if not isinstance(entries, dict):
                raise ValueError(f"{manifest}: expected a {kind} table")
            result.append((kind, entries))
    return result


def validate_dependencies(
    crate: Path, role: str, data: dict[str, Any], inherited: dict[str, Any]
) -> None:
    manifest = crate / "Cargo.toml"
    repo = crate.parents[2].resolve()
    api = "vellum_module" if role == "rules" else "vellum_module_client"
    for kind, entries in dependency_tables(data, manifest):
        allowed = {api}
        if kind == "dev-dependencies":
            allowed.add(f"{api}_testing")
        if kind == "build-dependencies":
            allowed.clear()
        known = {name: repo / API_PATHS[name] for name in allowed}
        for key, entry in entries.items():
            base = crate
            if isinstance(entry, dict) and entry.get("workspace") is True:
                if key not in inherited:
                    raise ValueError(
                        f"{manifest}: unknown workspace dependency {key!r}"
                    )
                entry = inherited[key]
                base = repo
            if not isinstance(entry, dict) or "path" not in entry:
                continue
            package = entry.get("package", key)
            path = relative_path(base, entry["path"], manifest)
            if (
                not isinstance(package, str)
                or path != known.get(package)
                or not (path / "Cargo.toml").is_file()
            ):
                raise ValueError(
                    f"{manifest}: invalid local dependency path {entry['path']!r}"
                )


def validate_crate(
    directory: Path, module: Module, role: str, inherited: dict[str, Any]
) -> None:
    crate = directory / role
    manifest = crate / "Cargo.toml"
    data = table(manifest)
    expected = package_name(module.id, role)
    package = data.get("package", {})
    if not isinstance(package, dict) or package.get("name") != expected:
        raise ValueError(f"{manifest}: conflicting package name, expected {expected!r}")
    validate_sources(crate, data, manifest)
    validate_dependencies(crate, role, data, inherited)


def discover(root: Path) -> list[Module]:
    """Read eligible module directories before generating or writing any outputs."""
    if root.is_symlink() or root.is_junction():
        raise ValueError(f"{root}: symlinks and junctions are not allowed")
    workspace_path = root.parent / "Cargo.toml"
    workspace = table(workspace_path).get("workspace", {})
    if not isinstance(workspace, dict):
        raise ValueError(f"{workspace_path}: expected a workspace table")
    inherited = workspace.get("dependencies", {})
    if not isinstance(inherited, dict):
        raise ValueError(f"{workspace_path}: expected a workspace dependencies table")
    found: list[Module] = []
    ids: set[str] = set()
    for directory in sorted(root.iterdir()):
        if directory.name == "registry":
            continue
        if directory.is_symlink() or directory.is_junction():
            raise ValueError(f"{directory}: symlinks and junctions are not allowed")
        if not directory.is_dir():
            continue
        validate_id(directory.name, directory)
        validate_tree(directory)
        path = directory / "module.toml"
        data = table(path)
        declared = validate_id(data.get("id"), path)
        if declared in ids:
            raise ValueError(f"{path}: duplicate module id {declared!r}")
        module = read_module(directory, declared, data)
        for role in module.roles:
            validate_crate(directory, module, role, inherited)
        ids.add(module.id)
        found.append(module)
    return found
