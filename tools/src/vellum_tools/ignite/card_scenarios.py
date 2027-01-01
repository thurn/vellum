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

The last, `card-scenarios:definitions`, runs the definition check (`CardDef::check` in
`engine/crates/vellum_card/src/check.rs`) of every card and plays nothing. An edit to the card
vocabulary can make any card malformed, and `gate_inputs` runs this check for one.

The check also plays the card's paired games, the same game with alike tokens in one slot and
in a slot each (`vellum_scenario pairs`). A card whose games differ fails, unless
`data/token-stack-differences.txt` names it, and a card that file names fails once its games
agree, until its line is removed. So the file only gets shorter. It is read as the unproven
list is: by each card's `digest`, and as one of the family's `digest_inputs`.

A tolerated card passes when its scenarios show too little (`unproven`) and nothing is wrong
(`failures`). A card is tolerated when `data/unproven-cards.txt` names it or its `// Provisional`
line has the debt `proof` (`provisional.py`). The list is not an input of the family, or each edit
would rerun every check. Whether it names a card is part of that card's `digest`, and the file is
one of the family's `digest_inputs`, so that an edit lists the checks again.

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
from pathlib import Path
from typing import IO, TYPE_CHECKING

from .. import paths
from . import Listed, Result, report

if TYPE_CHECKING:
    from .. import card_store

FAMILY = "card-scenarios"
# Part of every digest, so that a change to what a digest covers changes them all.
DIGEST_VERSION = "card-scenarios-v4"
# The cards whose paired games are known to differ, under a comment for each cause.
DIFFERENCES = "data/token-stack-differences.txt"
SCENARIO_PROGRAM = "engine/target/debug/vellum_scenario"
# The check of the rules library's scenarios no card's check plays, and the name
# `vellum_scenario check` runs it under (`card_check::LIBRARY`).
LIBRARY_CHECK = f"{FAMILY}:library"
LIBRARY = "(rules library)"
# The check of which cards every hand-written scenario names, and the name `vellum_scenario
# check` runs it under (`card_check::NAMES`).
NAMES_CHECK = f"{FAMILY}:names"
NAMES = "(scenario names)"
# The definition check of every card, and the name `vellum_scenario check` runs it under
# (`card_check::DEFINITIONS`).
DEFINITIONS_CHECK = f"{FAMILY}:definitions"
DEFINITIONS = "(definitions)"
# The checks that belong to no card file, which both listings hold.
CARDLESS: dict[str, str] = {
    LIBRARY_CHECK: LIBRARY,
    NAMES_CHECK: NAMES,
    DEFINITIONS_CHECK: DEFINITIONS,
}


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


def listed_name(check: str) -> str:
    """The name `data/unproven-cards.txt` calls a card check's card by: `<crate>/<set>/<card>`."""
    return check.removeprefix(f"{FAMILY}:")


def known_differences(root: Path) -> frozenset[str]:
    """The card files `data/token-stack-differences.txt` names, none if there is no file."""
    path = root / DIFFERENCES
    if not path.is_file():
        return frozenset()
    lines = (line.strip() for line in path.read_text(encoding="utf-8").splitlines())
    return frozenset(line for line in lines if line and not line.startswith("#"))


def ledger_problem(name: str, listed: bool, differs: list[object]) -> str | None:
    """What is wrong with a card whose paired games found `differs`, when `listed` says
    whether `data/token-stack-differences.txt` names its file, `name`."""
    if listed and not differs:
        return (
            f"{name}: its paired games agree now, so remove its line from {DIFFERENCES}"
        )
    if differs and not listed:
        return "\n".join(map(str, differs))
    return None


def digest(
    source: Mapping[str, object], listed: bool = False, differing: bool = False
) -> str:
    """A check's own input beyond its files: the hash of what decides its card's
    generated scenarios, which `vellum_scenario sources` printed, and whether
    `data/unproven-cards.txt` and `data/token-stack-differences.txt` name the card."""
    parts: list[object] = [DIGEST_VERSION, source["digest"]]
    if listed:
        parts.append("unproven")
    if differing:
        parts.append("differs")
    return hashlib.sha256(json.dumps(parts, sort_keys=True).encode()).hexdigest()


def listing(
    named: Mapping[str, str | None],
    sources: Iterable[Mapping[str, object]],
    files: Mapping[str, str],
    tolerated: Container[str] = (),
    differing: Container[str] = (),
) -> list[Listed]:
    """One check for each card file, where `named` maps each card file's path from the
    repository's root to its card's store name (None if the store has none), `sources` holds
    each built card file's `vellum_scenario sources` line, and `files` maps card names to card
    files. `tolerated` holds the names in `data/unproven-cards.txt`, and `differing` those in
    `data/token-stack-differences.txt`. A file the binary did not
    build is listed with no digest, and fails when it runs.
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
        named_in = listed_name(check)
        hashed = digest(source, named_in in tolerated, named_in in differing)
        out.append(Listed(check, [rel, *sorted(others - {rel})], digest=hashed))
    return out


def sources() -> list[dict[str, object]]:
    """Keep one successful dump across listings, even in different staging trees.

    The program embeds the registry, rules, helpers and every interaction partner.
    Any definition can change another card's plan, so reuse only the whole dump
    from identical program bytes. Resolve file names against today's store afterwards.
    """
    from ..card_files import read_cached_body, write_cached_body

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


def card_names(files: Iterable[Path] | None = None) -> dict[str, str | None]:
    """The given card files' store names by path, or every card file when listing."""
    from .. import card_files, card_store

    files = card_files.files() if files is None else files
    with card_store.Store(card_store.STORE) as store:
        spellings = card_files.Inventory(store).spellings()
        named: dict[str, str | None] = {}
        for path in files:
            found = card_files.record_of(path, store, spellings)
            named[path.relative_to(paths.REPO).as_posix()] = found[0] if found else None
        return named


def card_scenarios_list() -> list[Listed]:
    from .. import provisional

    named = card_names()
    files: dict[str, str] = {}
    for rel, name in named.items():
        if name is not None:
            files[name] = rel
            files.setdefault(name.split(" // ")[0], rel)
    tolerated = provisional.unproven_cards(paths.REPO)
    differing = known_differences(paths.REPO)
    listed = listing(named, sources(), files, tolerated, differing)
    return [*listed, *map(Listed, CARDLESS)]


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
    tolerated: Container[str] = (),
    differing: Container[str] = (),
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
    differs = entry.get("differs", [])
    assert isinstance(differs, list)
    problem = None
    if check not in CARDLESS:
        listed = listed_name(check) in differing
        problem = ledger_problem(listed_name(check), listed, differs)
    if check in tolerated and not failures and problem is None:
        return Result(check, "pass", "")
    expected = bool(differs) and not failures and not unproven
    passed = problem is None and (entry.get("outcome") == "pass" or expected)
    parts = [*failures, *unproven, *([problem] if problem else [])]
    return Result(check, "pass" if passed else "fail", "\n".join(map(str, parts)))


def results(
    wanted: list[str],
    named: Mapping[str, str | None],
    output: str,
    tolerated: Container[str] = (),
    differing: Container[str] = (),
) -> list[Result]:
    """Each wanted check's result from the lines `vellum_scenario check` printed, where `named`
    maps each wanted check to the card name it was run under. A check whose card the store
    lacks, or which the binary printed no line for, fails. A check in `tolerated` passes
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
        out.append(result_for(check, name, entry, tolerated, differing))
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
    listed = provisional.unproven_cards(paths.REPO)
    tolerated = {
        c
        for c in wanted
        if c in files
        and (
            listed_name(c) in listed or provisional.PROOF in provisional.read(files[c])
        )
    }
    differing = {listed_name(c) for c in wanted} & known_differences(paths.REPO)
    named.update(CARDLESS)
    asked = {c: named.get(c) for c in wanted}
    sink = emit if emit is not None else lambda res: report([res])
    out: list[Result] = []
    seen: set[str] = set()
    by_card: dict[str, list[str]] = {}
    for check in wanted:
        name = asked[check]
        if name is None:
            res = result_for(check, None, None, tolerated, differing)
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
                    res = result_for(check, card, entry, tolerated, differing)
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
                res = result_for(check, asked[check], None, tolerated, differing)
                sink(res)
                out.append(res)
                seen.add(check)
    return out
