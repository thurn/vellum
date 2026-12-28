"""The `card-scenarios` family of `ignite/checks/rust.toml`: one check per card file,
`card-scenarios:<crate>/<set>/<card>`, which runs that card's check
(`engine/crates/vellum_cards/src/card_check.rs`) through `vellum_scenario check`. `rust.py`
lists and runs it beside card-text.

The check of a card plays its hand-written scenarios, the rules library's for it and for what
it creates, and its generated scenarios, and plays every mutant of its definition against them.
So that an edit to one card file reruns only that card's check, each check's own inputs are
its card file and the files of the cards its hand-written scenarios list as `interaction`, and
its `digest` covers the hash that `vellum_scenario sources` prints of what decides its generated
scenarios: the positions they start from, what is done from each, and the definitions of the cards
there (`engine/crates/vellum_cards/src/derive/plan.rs`). The generator reads every card's
definition to choose those, so they are what another card's edit can change. The scenarios
themselves are not played to list the checks, which took five times the CPU.
The family's `inputs` are the engine crates other than the card files, whose edit reruns every
check. The digests decide nothing after such an edit, so Ignite then runs `names`, which lists
the same checks from the names of the card files.

One more check, `card-scenarios:library`, plays the rules library's scenarios that no card's
check plays: those listed under a card with no file that no card file creates, such as a prop
complete from the card store. They are in `vellum_cards`, so its only inputs are the family's.

Another, `card-scenarios:names`, checks which cards every hand-written scenario names
(`engine/crates/vellum_cards/src/scenario_names.rs`) and plays nothing. A card's own check does
this for its own scenarios, but an edit to another card can break them. It has no digest, so
Ignite hashes every card file into it, and `gate_inputs` in `ignite/checks/rust.toml` runs it in
the gate of every change to a card file, the rules library or the props.

A card file with the debt `proof` on its `// Provisional` line (`provisional.py`) passes when
its scenarios show too little (`unproven`) and nothing is wrong (`failures`).

The modules this one imports are imported inside its functions, as card-text's are, so that
they are inputs of this family alone (`rust.py` says why).
"""

from __future__ import annotations

import hashlib
import json
import subprocess
import sys
import tempfile
import threading
from collections.abc import Callable, Container, Iterable, Mapping
from io import BufferedReader
from pathlib import Path
from typing import IO, TYPE_CHECKING, cast

from .. import paths
from . import Listed, Result, report

if TYPE_CHECKING:
    from .. import card_store

FAMILY = "card-scenarios"
# Part of every digest, so that a change to what a digest covers changes them all.
DIGEST_VERSION = "card-scenarios-v4"
SCENARIO_PROGRAM = "engine/target/debug/vellum_scenario"
# The check of the rules library's scenarios no card's check plays, and the name
# `vellum_scenario check` runs it under (`card_check::LIBRARY`).
LIBRARY_CHECK = f"{FAMILY}:library"
LIBRARY = "(rules library)"
# The check of which cards every hand-written scenario names, and the name `vellum_scenario
# check` runs it under (`card_check::NAMES`).
NAMES_CHECK = f"{FAMILY}:names"
NAMES = "(scenario names)"
# The checks that belong to no card file, which both listings hold.
CARDLESS: dict[str, str] = {LIBRARY_CHECK: LIBRARY, NAMES_CHECK: NAMES}


def binary() -> Path:
    """The `vellum_scenario` binary the `engine-scenario` product builds."""
    return paths.built_program(paths.REPO, SCENARIO_PROGRAM)


def check_name(path: Path) -> str:
    """A card file's check: `card-scenarios:<crate>/<set>/<card>`, its path under engine/cards."""
    from .. import card_files

    return f"{FAMILY}:" + path.relative_to(card_files.CARDS).with_suffix("").as_posix()


def built_name(name: str, built: Iterable[str]) -> str | None:
    """The name Vellum builds the card the store calls `name` under: the store's, or, for a
    card with two faces, the front face's, the name a double-faced card has (CR 712.6a).
    """
    known = built if isinstance(built, (set, frozenset, Mapping)) else set(built)
    front = name.split(" // ")[0]
    return name if name in known else front if front in known else None


def files_by_name(store: card_store.Store) -> dict[str, str]:
    """Each card file, as a path from the repository's root, by the card's store name and by
    its front face's name."""
    from .. import card_files

    found: dict[str, str] = {}
    for path in card_files.files():
        name = card_files.name_of(path, store)
        if name is not None:
            rel = path.relative_to(paths.REPO).as_posix()
            found[name] = rel
            found.setdefault(name.split(" // ")[0], rel)
    return found


def digest(source: Mapping[str, object]) -> str:
    """A check's own input beyond its files: the hash of what decides its card's
    generated scenarios, which `vellum_scenario sources` printed."""
    parts: list[object] = [DIGEST_VERSION, source["digest"]]
    return hashlib.sha256(json.dumps(parts, sort_keys=True).encode()).hexdigest()


def listing(
    named: Mapping[str, str | None],
    sources: Iterable[Mapping[str, object]],
    files: Mapping[str, str],
) -> list[Listed]:
    """One check for each card file, where `named` maps each card file's path from the
    repository's root to its card's store name (None if the store has none), `sources` holds
    each built card file's `vellum_scenario sources` line, and `files` maps card names to card
    files. A file the binary did not build is listed with no digest, and fails when it runs.
    """
    by_card = {str(source["card"]): source for source in sources}
    out: list[Listed] = []
    for rel, name in named.items():
        check = check_name(paths.REPO / rel)
        card = built_name(name, by_card) if name is not None else None
        if card is None:
            out.append(Listed(check, [rel]))
            continue
        source = by_card[card]
        interaction = source.get("interaction", [])
        assert isinstance(interaction, list)
        others = {files[str(other)] for other in interaction if str(other) in files}
        out.append(Listed(check, [rel, *sorted(others - {rel})], digest=digest(source)))
    return out


def read_cached_body(name: str, key: str) -> bytes | None:
    try:
        cache = paths.cache_root() / "ignite" / name
        header, _, body = cache.read_bytes().partition(b"\n")
        if header == f"{key} {hashlib.sha256(body).hexdigest()}".encode():
            return body
    except OSError:
        pass
    return None


def write_cached_body(name: str, key: str, body: bytes) -> None:
    # Publish the key and output together. Concurrent listings can evict one another.
    try:
        cache = paths.cache_root() / "ignite" / name
        cache.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=cache.parent) as directory:
            pending = Path(directory) / cache.name
            pending.write_bytes(
                f"{key} {hashlib.sha256(body).hexdigest()}\n".encode() + body
            )
            pending.replace(cache)
    except OSError:
        pass


def sources() -> list[dict[str, object]]:
    """Keep one successful dump across listings, even in different staging trees.

    The program embeds the registry, rules, helpers and every interaction partner.
    Any definition can change another card's plan, so reuse only the whole dump
    from identical program bytes. Resolve file names against today's store afterwards.
    """
    program = binary()
    with program.open("rb") as file:
        key = hashlib.file_digest(file, "sha256").hexdigest()
    cache = "card-sources-v1"
    kept = read_cached_body(cache, key)
    if kept is not None:
        return parse_sources(kept)

    body = subprocess.run(
        [str(program), "sources"], capture_output=True, check=True
    ).stdout
    rows = parse_sources(body)
    write_cached_body(cache, key, body)
    return rows


def parse_sources(body: bytes) -> list[dict[str, object]]:
    return [json.loads(line) for line in body.splitlines() if line.strip()]


def store_digest(store: card_store.Store) -> bytes:
    store.file.seek(0)
    return hashlib.file_digest(cast(BufferedReader, store.file), "sha256").digest()


def cached_spellings(store: card_store.Store) -> dict[str, tuple[str, ...]]:
    """Share the store's spelling index across batches and checkouts with identical inputs."""
    from .. import card_files, card_store, set_groups

    content = store_digest(store)
    key = hashlib.sha256(content)
    for module in (card_files, card_store, set_groups):
        key.update(hashlib.sha256(Path(module.__file__).read_bytes()).digest())
    cache = "card-spellings-v1"
    if (body := read_cached_body(cache, key.hexdigest())) is not None:
        kept = cast(dict[str, list[str]], json.loads(body))
        return {module: tuple(names) for module, names in kept.items()}

    spellings = card_files.names_by_module(store)
    # Read from the same open file throughout, and avoid publishing if it changed in place.
    if store_digest(store) == content:
        body = json.dumps(spellings, separators=(",", ":")).encode()
        write_cached_body(cache, key.hexdigest(), body)
    return spellings


def card_names(files: Iterable[Path] | None = None) -> dict[str, str | None]:
    """The given card files' store names by path, or every card file when listing."""
    from .. import card_files, card_store

    files = card_files.files() if files is None else files
    with card_store.Store(card_store.STORE) as store:
        spellings = cached_spellings(store)
        named: dict[str, str | None] = {}
        for path in files:
            found = card_files.record_of(path, store, spellings)
            named[path.relative_to(paths.REPO).as_posix()] = found[0] if found else None
        return named


def card_scenarios_list() -> list[Listed]:
    named = card_names()
    files: dict[str, str] = {}
    for rel, name in named.items():
        if name is not None:
            files[name] = rel
            files.setdefault(name.split(" // ")[0], rel)
    return [*listing(named, sources(), files), *map(Listed, CARDLESS)]


def card_scenarios_names() -> list[Listed]:
    """The checks `card_scenarios_list` lists, from the names of the card files alone, for a
    change that edits the engine (`list_names` in `ignite/checks/rust.toml`). With no digest,
    Ignite hashes every card file into each check."""
    from .. import card_files

    rels = [path.relative_to(paths.REPO).as_posix() for path in card_files.files()]
    return [
        *(Listed(check_name(paths.REPO / rel), [rel]) for rel in rels),
        *map(Listed, CARDLESS),
    ]


def result_for(
    check: str,
    name: str | None,
    entry: Mapping[str, object] | None,
    provisional: Container[str] = (),
) -> Result:
    """One check's result from its card's JSON line, or a failure if missing."""
    if name is None:
        return Result(
            check, "fail", f"{check}: the card store has no card for this file"
        )
    if entry is None:
        return Result(
            check, "fail", f"vellum_scenario check printed nothing for {name}"
        )
    failures = entry.get("failures", [])
    assert isinstance(failures, list)
    unproven = entry.get("unproven", [])
    assert isinstance(unproven, list)
    if check in provisional and not failures:
        return Result(check, "pass", "")
    passed = entry.get("outcome") == "pass"
    said = "\n".join(map(str, [*failures, *unproven]))
    return Result(check, "pass" if passed else "fail", said)


def results(
    wanted: list[str],
    named: Mapping[str, str | None],
    output: str,
    provisional: Container[str] = (),
) -> list[Result]:
    """Each wanted check's result from the lines `vellum_scenario check` printed, where `named`
    maps each wanted check to the card name it was run under. A check whose card the store
    lacks, or which the binary printed no line for, fails. A check in `provisional` passes
    with unproven parts."""
    lines: dict[str, Mapping[str, object]] = {}
    for line in output.splitlines():
        if line.startswith("{"):
            entry = json.loads(line)
            lines[str(entry["card"])] = entry
    out: list[Result] = []
    for check in wanted:
        name = named.get(check)
        entry = lines.get(name) if name is not None else None
        out.append(result_for(check, name, entry, provisional))
    return out


def _write_stdin(stream: IO[str], text: str) -> None:
    try:
        stream.write(text)
    except BrokenPipeError:
        pass
    finally:
        try:
            stream.close()
        except BrokenPipeError:
            pass


def card_scenarios_run(
    checks: list[str],
    *,
    emit: Callable[[Result], None] | None = None,
) -> list[Result]:
    """Runs `vellum_scenario check` for `checks`, streaming each completed card's result through
    `emit` (defaulting to `report`) as soon as it prints so a hung or preempted batch keeps the
    verdicts of every card that already finished."""
    from .. import card_files, provisional

    prefix = f"{FAMILY}:"
    wanted = [c for c in checks if c.startswith(prefix)]
    if not wanted:
        return []
    # A tip batch may contain only a few cards. Resolve those files using the same
    # store lookup as the listing so each batch avoids walking the whole registry.
    files: dict[str, Path] = {}
    for check in wanted:
        rel = f"engine/cards/{check.removeprefix(prefix)}.rs"
        if card_files.FILE.fullmatch(rel):
            path = paths.REPO / rel
            if path.is_file():
                files[check] = path

    names = card_names(files.values()) if files else {}
    named = {check_name(paths.REPO / rel): name for rel, name in names.items()}
    unproven = {
        c
        for c in wanted
        if c in files and provisional.PROOF in provisional.read(files[c])
    }
    named.update(CARDLESS)
    asked = {c: named.get(c) for c in wanted}
    sink = emit if emit is not None else lambda res: report([res])
    out: list[Result] = []
    seen: set[str] = set()
    by_card: dict[str, list[str]] = {}
    for check in wanted:
        name = asked[check]
        if name is None:
            res = result_for(check, None, None, unproven)
            sink(res)
            out.append(res)
            seen.add(check)
        else:
            by_card.setdefault(name, []).append(check)

    # The names go on standard input: a batch of thousands overflows a command line on Windows.
    cards = list(by_card)
    if cards:
        # The standard error goes to a file. In a pipe that nothing reads until the results end, a
        # batch whose scenarios panic fills the pipe, and then both programs wait forever.
        with (
            tempfile.TemporaryFile("w+", encoding="utf-8", errors="replace") as errors,
            subprocess.Popen(
                [str(binary()), "check"],
                stdin=subprocess.PIPE,
                stdout=subprocess.PIPE,
                stderr=errors,
                text=True,
                encoding="utf-8",
            ) as proc,
        ):
            stdin, stdout = proc.stdin, proc.stdout
            assert stdin is not None and stdout is not None
            feeder = threading.Thread(
                target=_write_stdin,
                args=(stdin, "".join(f"{name}\n" for name in cards)),
                daemon=True,
            )
            feeder.start()
            for line in stdout:
                if not line.startswith("{"):
                    continue
                entry = json.loads(line)
                card = str(entry["card"])
                for check in by_card.get(card, ()):
                    if check in seen:
                        continue
                    res = result_for(check, card, entry, unproven)
                    sink(res)
                    out.append(res)
                    seen.add(check)
            feeder.join()
            rc = proc.wait()
            errors.seek(0)
            stderr = errors.read()
        if rc not in (0, 1):
            print(f"{FAMILY}: vellum_scenario check failed:\n{stderr}", file=sys.stderr)
            return out
        for check in wanted:
            if check not in seen:
                res = result_for(check, asked[check], None, unproven)
                sink(res)
                out.append(res)
                seen.add(check)
    return out
