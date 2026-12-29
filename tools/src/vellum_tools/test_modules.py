"""Keep files named as unit test modules out of ordinary engine builds.

Ignite's `skips_test_modules` products keep their binaries when these files change. If a
library, binary or build script reads one, later checks could run a stale program. Walk
module declarations and literal includes from the Cargo targets to catch those references.
"""

from __future__ import annotations

import re
import tomllib
from collections.abc import Iterator, Sequence
from pathlib import Path, PurePosixPath

from .card_names_lex import lex_c_like

CRATES = "engine/crates"
# `shared_source` in engine/crates/vellum_card_build/src/generate.rs reads the .rs files
# directly below src/ in these crates.
SCANNED = ("vellum_card_shared",)

MODULE: re.Pattern[str] = re.compile(
    r"^[ \t]*(?P<attrs>(?:#\[[^\[\]]*\]\s*)*)"
    r"(?:pub(?:\([^)]*\))?\s+)?mod\s+(?P<name>(?:r#)?\w+)\s*(?P<end>[;{])",
    re.M,
)
PATH: re.Pattern[str] = re.compile(r'#\[\s*path\s*=\s*"([^"]+)"\s*\]')
TEST_ONLY: re.Pattern[str] = re.compile(
    r"#\[\s*cfg\s*\(\s*(?:test\s*,?|all\s*\(\s*test\s*,[^\]]*\))\s*\)\s*\]"
)
INCLUDED: re.Pattern[str] = re.compile(r"\b(?P<macro>include(?:_str|_bytes)?)\s*!")
LITERAL_PATH: re.Pattern[str] = re.compile(r'[({\[]\s*"([^"]+)"')
BRACE: re.Pattern[str] = re.compile(r"[{}]")
WHY = (
    "Ignite keeps a built program when a file with this name changes "
    "(`skips_test_modules`). Use a test-only guard or give the file another name."
)


def is_test_module(below_src: str) -> bool:
    """Match the same paths as `is_test_module` in Ignite's `inputs_lib.rs`."""
    path = PurePosixPath(below_src)
    return (
        path.name == "tests.rs"
        or path.name.endswith("_tests.rs")
        or "tests" in path.parts[:-1]
    )


def roots(crate: Path) -> list[Path]:
    """The root files of a crate's library, binaries and build script."""
    manifest = tomllib.loads((crate / "Cargo.toml").read_text(encoding="utf-8"))
    targets = [manifest.get("lib", {}), *manifest.get("bin", [])]
    found = {crate / table["path"] for table in targets if "path" in table}
    if isinstance(build := manifest.get("package", {}).get("build", "build.rs"), str):
        found.add(crate / build)
    found.update((crate / "src/lib.rs", crate / "src/main.rs"))
    found.update(crate.glob("src/bin/*.rs"))
    found.update(crate.glob("src/bin/*/main.rs"))
    return sorted(path.resolve() for path in found if path.is_file())


def block_end(skeleton: str, start: int) -> int:
    depth = 1
    for brace in BRACE.finditer(skeleton, start):
        depth += 1 if brace[0] == "{" else -1
        if depth == 0:
            return brace.end()
    return len(skeleton)


def reached(path: Path, root: bool) -> Iterator[tuple[Path, int, bool]]:
    """Referenced files, their line numbers, and whether they are read as Rust source."""
    text = path.read_text(encoding="utf-8")
    if "mod" not in text and "include" not in text:
        return
    code, skeleton = lex_c_like(text, rust=True)
    below = path.parent if root or path.name == "mod.rs" else path.with_suffix("")
    scopes: list[tuple[int, Path]] = []
    test_blocks: list[tuple[int, int]] = []
    skip_until = 0
    for match in MODULE.finditer(skeleton):
        if match.start() < skip_until:
            continue
        while scopes and match.start() >= scopes[-1][0]:
            scopes.pop()
        inline = match["end"] == "{"
        if TEST_ONLY.search(match["attrs"]):
            if inline:
                skip_until = block_end(skeleton, match.end())
                test_blocks.append((match.end(), skip_until))
            continue
        named = PATH.search(code[match.start("attrs") : match.end("attrs")])
        directory = scopes[-1][1] if scopes else below
        name = match["name"].removeprefix("r#")
        if inline:
            scopes.append(
                (
                    block_end(skeleton, match.end()),
                    directory / (named[1] if named else name),
                )
            )
            continue
        line = text.count("\n", 0, match.start("name")) + 1
        if named:
            base = directory if scopes else path.parent
            yield (base / named[1]).resolve(), line, True
        else:
            for found in (directory / f"{name}.rs", directory / name / "mod.rs"):
                if found.is_file():
                    yield found.resolve(), line, True

    for match in INCLUDED.finditer(skeleton):
        if any(start <= match.start() < end for start, end in test_blocks):
            continue
        # The skeleton blanks literals, so match the argument in the comment-free source.
        if literal := LITERAL_PATH.match(code, match.end()):
            line = text.count("\n", 0, match.start()) + 1
            yield (path.parent / literal[1]).resolve(), line, match[
                "macro"
            ] == "include"


def skipped(crates: Path, path: Path) -> bool:
    if not path.is_relative_to(crates):
        return False
    parts = path.relative_to(crates).parts
    return parts[1:2] == ("src",) and is_test_module("/".join(parts[2:]))


def check(root: Path, only: Sequence[str] | None = None) -> list[str]:
    root = root.resolve()
    crates = root / CRATES
    if only is None:
        manifests = sorted(crates.glob("*/Cargo.toml"))
    else:
        affected: set[str] = set()
        for rel in only:
            parts = PurePosixPath(rel).parts
            if len(parts) >= 3 and parts[0] == "engine" and parts[1] == "crates":
                affected.add(parts[2])
        manifests = [
            crates / name / "Cargo.toml"
            for name in sorted(affected)
            if (crates / name / "Cargo.toml").is_file()
        ]
    problems: set[str] = set()
    for manifest in manifests:
        crate = manifest.parent
        if crate.name in SCANNED:
            for path in sorted((crate / "src").glob("*.rs")):
                if is_test_module(path.name):
                    problems.add(
                        f"{path.relative_to(root).as_posix()}:1: the build script reads "
                        f"this file from `src/`. {WHY}"
                    )
        starts = roots(crate)
        queue, seen = list(starts), set(starts)
        while queue:
            path = queue.pop()
            if skipped(crates, path):
                problems.add(
                    f"{path.relative_to(root).as_posix()}:1: a Cargo target starts here. {WHY}"
                )
                continue
            for found, line, rust_source in reached(path, path in starts):
                if skipped(crates, found):
                    problems.add(
                        f"{path.relative_to(root).as_posix()}:{line}: an ordinary build reads "
                        f"{found.relative_to(root).as_posix()}. {WHY}"
                    )
                elif (
                    rust_source
                    and found not in seen
                    and found.is_file()
                    and found.is_relative_to(root)
                ):
                    seen.add(found)
                    queue.append(found)
    return sorted(problems)
