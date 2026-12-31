"""Keep the installed module catalog and setup callbacks out of play."""

from __future__ import annotations

import subprocess
from collections import defaultdict, deque
from pathlib import Path

from . import rust_items
from .client.purity import rust_tokens
from .modules import graph, manifest

KERNEL = "engine/crates/vellum_kernel/src"
STATE = f"{KERNEL}/state.rs"
LAYOUT = f"{KERNEL}/layout.rs"
LAYOUT_TEST = f"{KERNEL}/table/tests/layout_contract.rs"
RUNTIME_TYPES: dict[str, tuple[str, ...]] = {
    STATE: ("State",),
    LAYOUT: ("Small",),
    f"{KERNEL}/format.rs": ("Format", "FormatRules"),
    f"{KERNEL}/table.rs": ("GameTable",),
    "engine/crates/vellum_session/src/game.rs": ("Game",),
    "engine/crates/vellum_session/src/session.rs": ("GameSession",),
    "engine/crates/vellum_protocol/src/lib.rs": ("GameUpdate",),
    "engine/crates/vellum_protocol/src/protocol/view.rs": ("PlayerView",),
    "engine/crates/vellum_protocol/src/protocol/players.rs": ("TablePlaces",),
    "client/crates/kit_frame/src/frame.rs": ("Frame",),
    "client/crates/game_hud/src/hud/input.rs": ("HudIn",),
}
SETUP_SYMBOLS: set[str] = {
    "Modes",
    "Mode",
    "ModeFactory",
    "ModeRegistration",
    "ClientRegistration",
    "SeatBadgeProvider",
    "ObjectLabelProvider",
    "ModuleRegistry",
    "Selection",
    "Setup",
    "SetupState",
    "SetupInput",
    "SetupQuestion",
    "SetupPolicy",
    "SetupAnswer",
    "mode_catalog",
    "module_catalog",
    "registry",
    "setup_state",
}
INPUTS: tuple[str, ...] = (
    "Cargo.toml",
    "Cargo.lock",
    "engine/**/Cargo.toml",
    "client/**/Cargo.toml",
    "modules/**/Cargo.toml",
    *RUNTIME_TYPES,
    LAYOUT_TEST,
)


class Incomplete(Exception):
    """A required source or locked graph could not be read."""


def module_paths(root: Path, metadata: graph.Row, lock: graph.Lock) -> list[str]:
    """Walk backwards from module and registry packages through all locked edges."""
    local = {
        graph.identity(row): graph.local_path(root, row)
        for row in metadata["packages"]
        if row["source"] is None
    }
    if {row["id"] for row in metadata["packages"] if row["source"] is None} != set(
        metadata["workspace_members"]
    ) or {graph.identity(row) for row in metadata["packages"]} != lock.keys():
        raise ValueError("incomplete locked Cargo resolution")

    registries = {
        key for key, path in local.items() if path.startswith("modules/registry/")
    }
    if not registries:
        raise ValueError("missing module registry packages")

    modules = {key for key, path in local.items() if path.startswith("modules/")}
    parents: dict[graph.Package, list[graph.Package]] = defaultdict(list)
    for owner, row in sorted(lock.items()):
        for dependency in row["dependencies"]:
            parents[dependency].append(owner)
    towards_module: dict[graph.Package, graph.Package | None] = dict.fromkeys(modules)
    todo = deque(sorted(modules))
    while todo:
        child = todo.popleft()
        for owner in parents[child]:
            if owner not in towards_module:
                towards_module[owner] = child
                todo.append(owner)

    assemblies = set(graph.Policy().assemblies)
    found = []
    for key, path in sorted(local.items(), key=lambda item: item[1]):
        if key in modules or path in assemblies or key not in towards_module:
            continue
        chain = [key]
        while (child := towards_module[chain[-1]]) is not None:
            chain.append(child)
        rule = "registry-dependency" if chain[-1] in registries else "module-dependency"
        names = " -> ".join(package[0] for package in chain)
        found.append(f"module-idle/{rule}: {names}")
    return found


def tokens(source: str) -> list[str]:
    return [token.text.removeprefix("r#") for token in rust_tokens(source)]


def item_tokens(source: str, item: rust_items.Item) -> list[str]:
    return tokens("\n".join(source.splitlines()[item.line - 1 : item.last]))


def contains(haystack: list[str], needle: list[str]) -> bool:
    return any(
        haystack[i : i + len(needle)] == needle
        for i, token in enumerate(haystack)
        if token == needle[0]
    )


def check_source(root: Path) -> list[str]:
    """Check the runtime declarations and both size assertions in the shipped sources."""
    found = []
    sources = {
        path: (root / path).read_text(encoding="utf-8")
        for path in (*RUNTIME_TYPES, LAYOUT_TEST)
    }
    for path, names in RUNTIME_TYPES.items():
        source = sources[path]
        items = rust_items.parse(source)
        words = tokens(source)
        aliases = {
            alias
            for symbol, keyword, alias in zip(words, words[1:], words[2:])
            if symbol in SETUP_SYMBOLS and keyword == "as" and alias.isidentifier()
        }
        forbidden = SETUP_SYMBOLS | aliases
        for name in names:
            item = next(
                (item for item in items if item.name == name and item.kind == "struct"),
                None,
            )
            if item is None:
                raise Incomplete(f"{path}: missing {name} declaration")
            declaration = item_tokens(source, item)
            for symbol in sorted(forbidden.intersection(declaration)):
                found.append(
                    f"{path}:{item.line}: module-idle/retained-setup: {name} holds {symbol}"
                )
            if path in (STATE, LAYOUT, f"{KERNEL}/format.rs"):
                for symbol in sorted(set(declaration)):
                    if symbol.isidentifier() and "hook" in symbol.lower():
                        found.append(
                            f"{path}:{item.line}: module-idle/small-hooks: {name} holds {symbol}"
                        )

    layout = sources[LAYOUT]
    small = next(
        (
            item
            for item in rust_items.parse(layout)
            if item.signature == "impl Layout for Small"
        ),
        None,
    )
    if small is None:
        raise Incomplete(f"{LAYOUT}: missing Small layout implementation")
    for item in small.children:
        if item.kind == "type" and "hook" in item.name.lower():
            declaration = item_tokens(layout, item)
            if declaration[-4:] == ["=", "(", ")", ";"]:
                continue
            found.append(
                f"{LAYOUT}:{item.line}: module-idle/small-hooks: {item.name} must be ()"
            )

    for path, kind, name, assertion in (
        (STATE, "const", "_", "assert!(size_of::<State<Small>>() == 21_736);"),
        (
            LAYOUT_TEST,
            "fn",
            "layout_contract",
            "assert_eq!(size_of::<State<Small>>(), 21_736);",
        ),
    ):
        source = sources[path]
        if not any(
            contains(item_tokens(source, item), tokens(assertion))
            for item in rust_items.parse(source)
            if item.kind == kind and item.name == name
        ):
            found.append(
                f"{path}: module-idle/small-size: keep the State<Small> size assertion"
            )
    return found


def check(root: Path) -> list[str]:
    try:
        found = check_source(root)
        metadata = graph.read_metadata(root)
        lock = graph.lock_packages(manifest.table(root / "Cargo.lock"))
        return found + module_paths(root, metadata, lock)
    except (OSError, subprocess.SubprocessError, ValueError, KeyError) as error:
        raise Incomplete(f"module-idle: {error}") from error
