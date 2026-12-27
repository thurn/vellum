"""The oracle check families, `oracle` and `oracle-generated`, which play Vellum's scenarios in
XMage and Forge and compare the results (docs/engine-architecture.md, section 17.2). The families
are declared in `ignite/checks/oracle.toml`.

Run from the repository's root as `python -m vellum_tools.ignite.oracle <verb> <family> ...`:

- `list oracle` prints one JSON line per scenario and engine: `{"check":
  "oracle:Trinket+Mage/Trinket+Mage+finds+nothing/xmage", "digest": "<hex>"}`. The scenarios are
  those `vellum_scenario dump --generated 100` writes, today's regression set: every card's own,
  those generated from card definitions, and the random ones of the first 100 seeds. Groups
  after the stage (`list oracle --stage author Trinket+Mage`) list only those cards' checks.
- `groups <family>` prints the names that may follow, for `ignite test` of named checks.
- `list oracle-generated` prints nothing, and `next oracle-generated` prints, in the same format, the random scenarios of a batch of seeds
  this machine has never yielded before: `{"check": "oracle-generated:1048577/forge", ...}`.
- `run <family> <check>...` plays the checks named and writes one JSON line per check that
  reached a verdict to the file named by `IGNITE_RESULTS`: `{"check", "outcome"}` and, for a
  failure or a pass with something to say, `message`. A check the oracles ended without judging
  gets no line, so Ignite records it as `incomplete`.

A check's `digest` is the input of its own that Ignite adds to its input hash: a hash of the
Java method and Forge JSON the exporters prepared for it (or their reasons for refusing it), and
its own engine's pin and Java harness files (`ENGINE_SIDES`), so an edit to the Forge harness
keeps every XMage check's hash. It also covers the engine and the entries of
`data/oracle-divergences.json`, `data/oracle-unconfirmed.json` and
`data/oracle-exporter-gaps.json` that name the scenario for that engine, since they turn a failure into a pass.

The family's `inputs` are only `RUN_MODULES`, the modules whose code still decides a verdict
once the scenario is exported. The modules that only build the exported text, and the inputs
of the `engine-scenario` product that dumps the scenarios, are `digest_inputs`: an edit to one of
them relists the family, and reruns only the checks whose exported text changed.

The listing streams the dump, one scenario per line, and takes each line's export digest from
a cache that outlives the build (`oracle_listing`), so a relisting exports only the lines that
changed. A scoped or narrowed listing of an unchanged dump reads the saved copy instead of
dumping again. `run` dumps only the scenarios its checks name (`--names`).

A random scenario's line also names, as its `inputs`, the card files its setup draws. The
family sets `own_inputs_run_in_gate`, so a landing that adds or edits one of those files runs
the scenario in its gate instead of leaving it to the tip.

The entries of those two files keep their meaning. A divergence that the oracle shows is a pass
whose message quotes the reason; stale divergence and exporter-gap entries are reported in
passing messages. An unsupported scenario,
one the exporter cannot express, is a pass whose message says why: Ignite has no skipped
outcome, and it is no evidence of a bug.

Each verb needs the oracles that `just oracle-setup` builds. Without them `list` and `next`
fail, which leaves the family `incomplete`, and `run` reports nothing. A Java harness file of the repository that does not compile is not
that: each wanted check of its engine fails, with the compiler's first errors as its message.

Check names have no spaces, so a card's and a scenario's names are escaped as in a URL's query
(`quote_plus`), with `/` escaped too, since it separates the parts.

The oracle runner functions come from `oracles.py`, which imports no orchestration module at
load time; this module imports neither it nor any other module the switch to Ignite deletes.
"""

from __future__ import annotations

import functools
import hashlib
import heapq
import json
import os
import secrets
import shutil
import subprocess
import sys
import tempfile
import threading
from collections.abc import Iterable, Iterator, Mapping, Sequence
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import IO, Any, cast
from urllib.parse import quote_plus, unquote_plus

from .. import (
    card_files,
    oracle_exports,
    oracle_lists,
    oracle_runner,
    oracles,
    paths,
    system,
)
from . import oracle_listing, oracle_seeds

RESULTS_ENV = "IGNITE_RESULTS"
FAMILIES = ("oracle", "oracle-nightly", "oracle-generated")
ENGINES = ("xmage", "forge")

GENERATED: str = oracle_seeds.GENERATED
GENERATED_PREFIX: str = oracle_seeds.GENERATED_PREFIX

# The first seed a machine explores is a random multiple of this, so two machines explore
# different seeds, all far above the regression set's 1 to 100.
REGION = 1 << 20

# The Java harness files whose contents each engine's digests cover besides its pin. XMage's
# base class for the exported tests lives beside the Python tools. Each engine's checks hash
# only their own engine's files: when every harness file entered every digest, an edit to the
# Forge harness reran all ~7,200 XMage checks as well.
ENGINE_SIDES: dict[str, tuple[str, ...]] = oracle_runner.ENGINE_SIDES

# Where the harness files are; `ignite/checks/oracle.toml` names the same paths in
# `digest_inputs`, and a test holds every file they match to one engine of `ENGINE_SIDES`.
SIDE_GLOBS: tuple[str, ...] = (
    "tools/oracles/**/*.java",
    "tools/src/vellum_tools/VellumScenarioTest.java",
)

# The modules whose code decides a check's verdict beyond the exported text its digest
# hashes: this adapter, the runners that compile and play the exports, the summary that reads
# the oracles' results and the helpers they use. These alone are the family's `inputs`. Every
# other module the adapter loads only builds the exported Java and Forge JSON, which the
# digest hashes, so it is a `digest_input`: in the 7 days to 2026-12-10, a third of the tip
# rounds that reran the whole family had edited only such a module. A module that gains code
# run after the export (as `xmage_java.write` was, before it moved to `oracle_runner`) belongs
# here. `tools/tests/test_ignite_inputs.py` holds the family's `inputs` to this list.
RUN_MODULES: tuple[str, ...] = (
    "tools/src/vellum_tools/__init__.py",
    "tools/src/vellum_tools/deps.py",
    "tools/src/vellum_tools/ignite/oracle.py",
    "tools/src/vellum_tools/oracle_batch.py",
    "tools/src/vellum_tools/oracle_exports.py",
    "tools/src/vellum_tools/oracle_linux.py",
    "tools/src/vellum_tools/oracle_lists.py",
    "tools/src/vellum_tools/oracle_pack.py",
    "tools/src/vellum_tools/oracle_runner.py",
    "tools/src/vellum_tools/oracle_summary.py",
    "tools/src/vellum_tools/oracles.py",
    "tools/src/vellum_tools/paths.py",
    "tools/src/vellum_tools/system.py",
)

# The longest message a result carries.
MESSAGE_LIMIT = 300

# Characters that stay as they are in a check name; `+` and `/` are escaped.
SAFE = "!$&'()*,;:=@"


# --- Names ---


def check_name(family: str, entry: Mapping[str, object], engine: str) -> str:
    """The check that plays `entry` in `engine`."""
    card, name = cast(str, entry["card"]), cast(str, entry["name"])
    if family == "oracle-generated":
        return f"{family}:{name.removeprefix(GENERATED_PREFIX)}/{engine}"
    return (
        f"{family}:{quote_plus(card, safe=SAFE)}/{quote_plus(name, safe=SAFE)}/{engine}"
    )


def parse_name(check: str) -> tuple[str, str, str]:
    """The card, scenario and engine a check names."""
    family, _, rest = check.partition(":")
    parts = rest.split("/")
    if family == "oracle-generated" and len(parts) == 2:
        return GENERATED, f"{GENERATED_PREFIX}{parts[0]}", parts[1]
    if family in {"oracle", "oracle-nightly"} and len(parts) == 3:
        return unquote_plus(parts[0]), unquote_plus(parts[1]), parts[2]
    raise ValueError(f"not a check of the oracle families: {check!r}")


# --- Digests ---


def side(repo: Path, engine: str) -> str:
    """A hash of one engine's side: its pinned commit and its Java harness files."""
    pin = next(o.commit for o in oracles.ORACLES if o.name == engine)
    return oracle_runner.side_hash(repo, engine, pin)


def allowlisted(repo: Path) -> dict[tuple[str, str], list[dict[str, str]]]:
    """The entries of the disagreement and exporter-gap lists, by engine and "card / scenario"."""
    found: dict[tuple[str, str], list[dict[str, str]]] = {}
    for name in (
        "oracle-divergences.json",
        "oracle-unconfirmed.json",
        "oracle-exporter-gaps.json",
    ):
        for e in oracle_lists.entries(repo / "data" / name):
            key = (e["oracle"], f"{e['card']} / {e['scenario']}")
            found.setdefault(key, []).append({"list": name, **e})
    return found


def digest(
    side_hash: str,
    export: str,
    engine: str,
    listed: Sequence[Mapping[str, str]],
) -> str:
    """A check's own input: its engine's side, its scenario's exported input (as
    `oracle_exports.Exports.keys` hashes it), its engine and the list entries naming it.
    """
    parts: list[object] = ["ignite-oracle-v2", side_hash, export, engine, list(listed)]
    text = json.dumps(parts, sort_keys=True)
    return hashlib.sha256(text.encode()).hexdigest()


def card_paths(repo: Path) -> dict[str, str]:
    """Each implemented card's file, as a path from `repo`, by the card's name."""
    found = card_files.implemented(
        repo / "engine" / "cards", repo / "data" / "card-store.tsv"
    )
    return {name: path.relative_to(repo).as_posix() for name, path in found.items()}


def drawn(setup: object, files: Mapping[str, str]) -> list[str]:
    """The files of the implemented cards a generated scenario's setup names, sorted. The
    setup names a card by a string, in a zone's list or as a permanent's `card`."""
    found: set[str] = set()
    pending = [setup]
    while pending:
        item = pending.pop()
        if isinstance(item, str):
            if item in files:
                found.add(files[item])
        elif isinstance(item, Mapping):
            pending.extend(cast(Mapping[str, object], item).values())
        elif isinstance(item, list):
            pending.extend(cast(list[object], item))
    return sorted(found)


def lines(
    family: str,
    entries: Sequence[Mapping[str, object]],
    exports: Mapping[str, str],
    repo: Path,
    files: Mapping[str, str] | None = None,
    include_card_paths: bool = False,
) -> list[dict[str, object]]:
    """The list lines of `entries`, each played in both engines. A random scenario's line also
    names, as its own `inputs`, the files of the cards its setup draws (from `files`, card
    paths by name, read from `repo` when None): `own_inputs_run_in_gate` in
    `ignite/checks/oracle.toml` then runs it in the gate of a landing that adds or edits one of
    them, since a card a landing adds changes only the few seeds whose draws it wins."""
    sides = {engine: side(repo, engine) for engine in ENGINES}
    listed = allowlisted(repo)
    out: list[dict[str, object]] = []
    for entry in entries:
        label = oracle_exports.label(entry)
        inputs: list[str] = []
        # Only the regression family has a gate; an exploration family's checks run once.
        if family != "oracle-generated" and entry["card"] == GENERATED:
            if files is None:
                files = card_paths(repo)
            inputs = drawn(entry.get("setup"), files)
        elif (
            include_card_paths
            and files
            and (card_path := files.get(str(entry["card"])))
        ):
            inputs = [card_path]
        for engine in ENGINES:
            name = check_name(family, entry, engine)
            line: dict[str, object] = {
                "check": name,
                "digest": digest(
                    sides[engine],
                    exports[label],
                    engine,
                    listed.get((engine, label), []),
                ),
            }
            if inputs:
                line["inputs"] = inputs
            out.append(line)
    return out


# --- The scenario dump ---


def binary(repo: Path) -> Path:
    """The `vellum_scenario` binary the `engine-scenario` build product makes."""
    return paths.built_program(repo, "engine/target/debug/vellum_scenario")


def dump_command(repo: Path) -> list[str]:
    return [str(binary(repo)), "dump"]


def _relay_progress(stream: IO[bytes], kept: list[str]) -> None:
    """Keep what the dump writes on its standard error for the message of a failure, and pass on
    its lines of progress as they come. The dump writes its first scenario only after it has
    worked through every card, and Ignite ends a listing that is silent for 15 minutes.
    """
    with stream:
        for raw in stream:
            line = raw.decode(errors="replace")
            kept.append(line)
            if line.startswith(PROGRESS):
                print(line, end="", file=sys.stderr, flush=True)


# How a line of progress of `vellum_scenario dump` starts.
PROGRESS = "vellum_scenario: "


def dump_lines(
    repo: Path,
    generated: int,
    seed: int | None = None,
    names: Iterable[str] | None = None,
    cards: Iterable[str] | None = None,
    page: int | None = None,
    pages: bool = False,
) -> Iterator[bytes]:
    """The lines `vellum_scenario dump` writes, one scenario each, as it writes them: with the
    random scenarios of `generated` seeds from `seed` on (from the binary's own first seed
    when None), only the scenarios `names` gives as labels when it is not None, and only the
    cards `cards` names when it is not None. A page starts at a card offset and includes
    the row count trailer that `oracle_listing.Page` verifies; with `pages=True`, streams
    consecutive pages from that offset onward in one process."""
    with tempfile.TemporaryDirectory(prefix="vellum-ignite-oracle-") as work:
        command = [*dump_command(repo), "--generated", str(generated)]
        if page is not None:
            flag = "--pages" if pages else "--page"
            command += [flag, str(page), str(oracle_listing.PAGE_CARDS)]
        if seed is not None:
            command += ["--seed", str(seed)]
        if names is not None:
            listed = Path(work) / "names.txt"
            listed.write_text("".join(f"{name}\n" for name in names))
            command += ["--names", str(listed)]
        if cards is not None:
            listed_cards = Path(work) / "cards.txt"
            listed_cards.write_text("".join(f"{card}\n" for card in cards))
            command += ["--cards", str(listed_cards)]
        process = subprocess.Popen(
            command, stdout=subprocess.PIPE, stderr=subprocess.PIPE
        )
        out = cast(IO[bytes], process.stdout)
        errors: list[str] = []
        relay = threading.Thread(
            target=_relay_progress, args=(cast(IO[bytes], process.stderr), errors)
        )
        relay.start()
        try:
            yield from out
        except BaseException:
            # The reader stopped early, or failed: the rest of the dump is not wanted.
            process.kill()
            process.wait()
            raise
        finally:
            out.close()
            relay.join()
        if process.wait() != 0:
            raise RuntimeError(f"{' '.join(command)} failed:\n{''.join(errors)}")


def dump(
    repo: Path,
    generated: int,
    seed: int | None = None,
    names: Iterable[str] | None = None,
) -> list[dict[str, object]]:
    """The scenarios `dump_lines` gives, parsed."""
    return [json.loads(line) for line in dump_lines(repo, generated, seed, names)]


@functools.cache
def xmage_cards() -> set[str]:
    """The cards XMage implements at its checkout, read once per process."""
    return oracle_exports.xmage_java.xmage_cards(oracles.checkout(oracles.XMAGE))


def exported(
    entries: list[dict[str, object]], indices: list[int] | None = None
) -> dict[str, str]:
    """Each entry's exported input, by label; needs the XMage checkout. `indices` gives each
    entry's place among its card's scenarios in the whole dump."""
    prepared = oracle_exports.Exports.prepare(
        entries, oracles.checkout(oracles.XMAGE), indices, xmage_cards()
    )
    return prepared.keys()


def kept(entry: dict[str, object]) -> dict[str, object]:
    """What the listing keeps of a dumped scenario: its card and name, and a random scenario's
    setup, whose cards `drawn` reads."""
    out: dict[str, object] = {"card": entry["card"], "name": entry["name"]}
    if entry["card"] == GENERATED:
        out["setup"] = entry.get("setup")
    return out


# --- list and next ---


# At the measured 24 CPU seconds of JVM startup and 0.016 seconds per check,
# 256 scenarios in both engines leave time for export within the family share.
SAMPLE_SCENARIOS = 256


def gate_paths(history: Any) -> frozenset[str]:
    """The changed paths a `gate` listing selects card scenarios from."""
    if raw := os.environ.get("IGNITE_GATE_PATHS"):
        items = json.loads(raw)
        if not isinstance(items, list) or not all(isinstance(p, str) for p in items):
            raise ValueError("Expected a JSON list of edited paths")
        return frozenset(items)
    if not history.supplied_paths:
        raise ValueError("The gate must provide the paths changed by the landing")
    return history.paths


def gate_cards(
    family: str,
    history: Any,
    paths: frozenset[str],
    files: Mapping[str, str],
) -> list[str] | None:
    """The cards whose scenarios a `gate` listing can keep, or None when any required
    check of `family` is ambiguous and needs a full dump."""
    wanted: set[str] = {card for card, rel in files.items() if rel in paths}
    prefix = f"{family}:"
    for check in history.required:
        if not check.startswith(prefix):
            continue
        try:
            card, scenario, engine = parse_name(check)
        except ValueError:
            return None
        if engine not in ENGINES:
            return None
        if check_name(family, {"card": card, "name": scenario}, engine) != check:
            return None
        wanted.add(card)
    return sorted(wanted)


def scoped(
    family: str,
    entries: Iterable[oracle_listing.Listed],
    repo: Path,
    stage: str,
    history: Any = None,
    files: dict[str, str] | None = None,
) -> tuple[list[oracle_listing.Listed], dict[str, str] | None]:
    from . import stage_history

    if history is None:
        history = stage_history.read()
    required: list[oracle_listing.Listed] = []

    def optional() -> Iterator[oracle_listing.Listed]:
        for item in entries:
            if any(
                check_name(family, item.entry, e) in history.required for e in ENGINES
            ):
                required.append(item)
            else:
                yield item

    if stage == "gate":
        paths = gate_paths(history)
        if files is None:
            files = card_paths(repo)
        edited = [
            item for item in optional() if files.get(str(item.entry["card"])) in paths
        ]
        return required + edited, files
    if stage != "candidate":
        raise ValueError(f"Unexpected oracle stage {stage}")

    from statistics import median

    prior = [
        score for name, score in history.scores.items() if name.startswith("oracle:")
    ]
    initial: float = median(prior) if prior else 0.0

    def rank(item: oracle_listing.Listed) -> tuple[bool, float, str]:
        entry = item.entry
        names = [check_name(family, entry, e) for e in ENGINES]
        failed = any(
            name in history.failed
            or name.replace("oracle:", "oracle-nightly:", 1) in history.failed
            for name in names
        )
        return (
            not failed,
            -max(history.scores.get(name, initial) for name in names),
            oracle_exports.label(entry),
        )

    # Keep at most the candidate sample's worth of optional parsed scenarios as the dump
    # streams. Required scenarios take preference once their total is known.
    ranked = heapq.nsmallest(SAMPLE_SCENARIOS, optional(), key=rank)
    limit = max(0, SAMPLE_SCENARIOS - len(required))
    return required + ranked[:limit], None


def group_names(repo: Path) -> dict[str, list[str]]:
    """The groups a listing can be narrowed to, as `list_groups` of
    `ignite/checks/oracle.toml` reads them: each card's escaped name, as check names carry it,
    and the random scenarios'. The dump names a card of two faces by its front face or by both,
    so each is listed under either. A name missing here makes Ignite list the whole family.
    """
    cards = set(card_paths(repo))
    cards |= {card.partition(" // ")[0] for card in cards}
    cards.add(GENERATED)
    return {
        "groups": sorted(quote_plus(card, safe=SAFE) for card in cards),
        "reserved": [],
    }


def list_checks(
    family: str, repo: Path, stage: str = "legacy", groups: Sequence[str] = ()
) -> list[dict[str, object]]:
    """The family's list lines. Each dumped line's digest comes from the export cache
    (`oracle_listing`) or, on a miss, from exporting it. A stage that wants every scenario
    reads a page of cards at a time, exports each page's misses, and resumes after the last
    page saved for the same build (`oracle_listing.nightly`); a scoped stage holds them until
    it has chosen its scenarios, and exports only the chosen. With `groups` (`group_names`), the
    dump writes only those cards' scenarios and every one of them is listed, whatever the
    stage: a dump of the whole pool to find a few named checks took over 20 minutes."""
    if family == "oracle-generated":
        return []  # An exploration family's checks come from next.
    oracles.require_built()
    history = None
    files: dict[str, str] | None = None
    cards: list[str] | None = None
    generated = oracles.GENERATED
    if groups:
        cards = sorted({unquote_plus(group) for group in groups})
        generated = oracles.GENERATED if GENERATED in cards else 0
    elif stage == "gate":
        from . import stage_history

        history = stage_history.read()
        paths = gate_paths(history)
        files = card_paths(repo)
        cards = gate_cards(family, history, paths, files)
        if cards is not None:
            if not cards:
                print("oracle: listed 0 scenarios, exported 0", file=sys.stderr)
                return []
            generated = oracles.GENERATED if GENERATED in cards else 0
    key = oracle_listing.exporter_key(repo, [o.commit for o in oracles.ORACLES])
    with oracle_listing.Cache.open(oracle_listing.path(), key, repo) as cache:
        if not groups and stage in {"author", "nightly", "legacy"}:
            # Every scenario, a page of cards at a time: in one dump, minutes pass before the
            # first line, and a landing in a container of four cores was ended as hung.
            picked = oracle_listing.nightly(
                oracle_listing.page_key(binary(repo), generated, key, repo),
                lambda start: dump_lines(repo, generated, page=start),
                cache,
                kept,
                exported,
                dump_pages=lambda start: dump_lines(
                    repo, generated, page=start, pages=True
                ),
            )
        else:
            dump_key = oracle_listing.page_key(binary(repo), generated, key, repo)
            stream = cache.saved_dump(
                json.dumps([dump_key, cards]),
                lambda: dump_lines(repo, generated, None, None, cards),
            )
            found = oracle_listing.read(stream, cache, kept)
            if groups:
                picked = list(found)
            else:
                picked, files = scoped(family, found, repo, stage, history, files)
            oracle_listing.finish(picked, cache, exported)
        cache.prune()
        print(
            f"oracle: listed {cache.listed} scenarios, exported {cache.exported}",
            file=sys.stderr,
        )
    # The whole-pool dumps that listings kept before the export cache, 650 MB each.
    shutil.rmtree(oracles.root() / "ignite" / "dumps", ignore_errors=True)
    exports = {
        oracle_exports.label(item.entry): cast(str, item.export) for item in picked
    }
    return (
        lines(
            family,
            [item.entry for item in picked],
            exports,
            repo,
            files,
            include_card_paths=stage == "gate" and not groups,
        )
        if picked
        else []
    )


def state_path() -> Path:
    path = paths.cache_root() / "ignite"
    path.mkdir(parents=True, exist_ok=True)
    return path / "oracle-generated.json"


def take_seeds(state: Path, count: int) -> int:
    """Reserves `count` seeds this machine has never yielded and returns the first. The state
    file records the next free seed; it is written before the seeds are used, so a run that
    stops midway never yields them again."""
    with system.file_lock(state.with_suffix(".lock")):
        start = (
            int(json.loads(state.read_text())["next"])
            if state.is_file()
            else (secrets.randbits(32) + 1) * REGION
        )
        state.write_text(json.dumps({"next": start + count}) + "\n")
    return start


def next_checks(
    family: str, repo: Path, state: Path, count: int = oracle_seeds.BATCH
) -> list[dict[str, object]]:
    if family != "oracle-generated":
        raise ValueError(
            f"{family} is a regression family: its checks come from `list`"
        )
    oracles.require_built()
    start = take_seeds(state, count)
    entries, panics = oracle_seeds.dump_seeds(
        functools.partial(dump, repo), list(range(start, start + count))
    )
    # A seed that panics the engine is a finding, so its check is listed too, for one oracle.
    # `run` meets the same panic and reports it.
    listed = lines(family, entries, exported(entries), repo)
    for seed, _ in panics:
        listed.append({"check": f"{family}:{seed}/{ENGINES[0]}"})
    return listed


# --- run ---


def clip(text: str) -> str:
    text = " ".join(text.split())
    return text if len(text) <= MESSAGE_LIMIT else text[: MESSAGE_LIMIT - 1] + "…"


def selected(
    family: str, names: Sequence[str], repo: Path
) -> tuple[list[dict[str, object]], dict[str, set[str]]]:
    """The dumped scenarios the checks name, and the engines each label is named for."""
    wanted: dict[str, set[str]] = {}
    for name in names:
        card, scenario, engine = parse_name(name)
        wanted.setdefault(f"{card} / {scenario}", set()).add(engine)
    if not wanted:
        return [], wanted
    generated = (
        oracles.GENERATED
        if any(label.startswith(f"{GENERATED} / ") for label in wanted)
        else 0
    )
    entries = dump(repo, generated, None, sorted(wanted))
    return [e for e in entries if oracle_exports.label(e) in wanted], wanted


def verdict(scenario: Mapping[str, object], stale_gap: bool) -> dict[str, str]:
    """The result line's outcome and message for one engine's report of a scenario."""
    status = scenario["status"]
    if stale_gap:
        return {
            "outcome": "pass",
            "message": "the scenario no longer fails here, so its entry in "
            "data/oracle-exporter-gaps.json is stale",
        }
    if status == "pass":
        if scenario.get("stale_allowlist"):
            return {
                "outcome": "pass",
                "message": "the scenario passes, so its entry in "
                "data/oracle-divergences.json or data/oracle-unconfirmed.json is stale",
            }
        return {"outcome": "pass"}
    if status == "allowlisted":
        return {
            "outcome": "pass",
            "message": clip(
                f"known divergence ({scenario.get('cr', '')}): {scenario['reason']}"
            ),
        }
    failure = scenario.get("failure") or scenario.get("failures")
    if status == "unsupported" and not failure:
        # An exporter that cannot express a scenario has no comparison to report.
        # Ignite has no skipped outcome, so keep the explanation on a passing result.
        reason = scenario.get("reason")
        if not isinstance(reason, str) or not reason.strip():
            return {"outcome": "fail", "message": "unsupported without an explanation"}
        return {"outcome": "pass", "message": clip(f"unsupported: {reason}")}
    if isinstance(failure, list):
        failure = "; ".join(str(f) for f in cast(list[object], failure))
    return {"outcome": "fail", "message": clip(str(failure or "failed"))}


def report(
    family: str,
    engine: str,
    result: dict[str, object],
    wanted: Mapping[str, set[str]],
) -> list[dict[str, str]]:
    """The result lines of one engine's summary, for the checks named. Exporter gaps are
    applied first, as `vl oracle` applies them."""
    stale = set(oracles.apply_gaps(engine, result))
    out: list[dict[str, str]] = []
    for s in cast(list[dict[str, object]], result["scenarios"]):
        label = oracle_exports.label(s)
        if engine in wanted.get(label, set()):
            outcome = verdict(s, label in stale)
            out.append({"check": check_name(family, s, engine), **outcome})
    return out


def append(results: Path, found: Sequence[Mapping[str, str]]) -> None:
    with results.open("a") as out:
        for line in found:
            out.write(json.dumps(line) + "\n")


def chunk_outcome(
    family: str,
    engine: str,
    entries: Sequence[Mapping[str, object]],
    wanted: Mapping[str, set[str]],
    outcome: str,
    error: Exception,
) -> list[dict[str, str]]:
    """The chunk-wide outcome for each requested check of the affected engine."""
    message = clip(str(error))
    return [
        {"check": check_name(family, e, engine), "outcome": outcome, "message": message}
        for e in entries
        if engine in wanted.get(oracle_exports.label(e), set())
    ]


def run_checks(family: str, names: Sequence[str], repo: Path, results: Path) -> None:
    """Plays the named checks under the shared oracle lock, with as many engines at once as fit
    in the core grant. The random scenarios are played in chunks, and each engine's results of
    a chunk are written as it finishes, so a command stopped at its time limit keeps them. A
    regression family is one chunk, because one compiled test class holds a card's scenarios.
    A broken harness fails the affected checks. A run stopped by an oracle error leaves
    its exploration checks incomplete so Ignite can play them again.
    """
    oracles.require_built()
    entries: list[dict[str, object]]
    wanted: dict[str, set[str]]
    if family == "oracle-generated":
        entries, wanted, failed = oracle_seeds.selected(
            family, names, functools.partial(dump, repo)
        )
        append(results, failed)
    else:
        entries, wanted = selected(family, names, repo)
    if not entries:
        return
    exports: oracle_exports.Exports = oracle_exports.Exports.prepare(
        entries, oracles.checkout(oracles.XMAGE)
    )
    results_lock: threading.Lock = threading.Lock()

    def run_engine(engine: str, part: list[dict[str, object]], number: int) -> None:
        # The first chunk uses the names a run of one chunk always has.
        suffix = f"-{number}" if number else ""
        mine = exports.only(part) if len(part) < len(entries) else exports
        try:
            if engine == "xmage":
                log = oracles.log_dir() / f"ignite-xmage{suffix}.log"
                log.write_text("")
                result = oracles.check_xmage(mine, log)
            else:
                work: Path = oracles.root() / f"ignite{suffix}"
                work.mkdir(exist_ok=True)
                log = oracles.log_dir() / f"forge-oracle{suffix}.log"
                result = oracles.check_forge(mine, work, log)
        except oracle_runner.HarnessCompileError as e:
            print(f"oracle: {engine}: {e}", file=sys.stderr)
            found = chunk_outcome(family, engine, part, wanted, "fail", e)
        except (
            oracles.StepFailed,
            RuntimeError,
            subprocess.CalledProcessError,
        ) as e:
            print(f"oracle: {engine}: {e}", file=sys.stderr)
            if not generated:
                return
            # Ignite replays incomplete checks, but files missing results as failures.
            found = chunk_outcome(family, engine, part, wanted, "incomplete", e)
        else:
            found = report(family, engine, result, wanted)
        with results_lock:
            append(results, found)

    width = oracle_seeds.lanes()
    generated = family == "oracle-generated"
    parts = oracle_seeds.chunks(entries, width) if generated else [entries]
    # XMage takes longer than Forge, so its chunks start first and none is left alone at the end.
    runs = [
        (engine, part, number)
        for engine in ENGINES
        if any(engine in want for want in wanted.values())
        for number, part in enumerate(parts)
    ]
    with oracles.locked():
        if width == 1 or len(runs) == 1:
            for run in runs:
                run_engine(*run)
        else:
            with ThreadPoolExecutor(max_workers=width) as pool:
                for future in [pool.submit(run_engine, *run) for run in runs]:
                    future.result()


def main(argv: Sequence[str]) -> int:
    repo = Path.cwd()
    verbs = ("groups", "list", "next", "run")
    if len(argv) < 2 or argv[0] not in verbs or argv[1] not in FAMILIES:
        print(__doc__, file=sys.stderr)
        return 1
    verb, family, rest = argv[0], argv[1], list(argv[2:])
    stage = "legacy"
    if len(rest) >= 2 and rest[0] == "--stage":
        stage, rest = rest[1], rest[2:]
        if stage not in {"gate", "candidate", "author", "nightly", "legacy"}:
            return 1
    try:
        if verb == "groups":
            print(json.dumps(group_names(repo)))
            return 0
        if verb in ("list", "next"):
            found = (
                list_checks(family, repo, stage, rest)
                if verb == "list"
                else next_checks(
                    family, repo, state_path(), oracle_seeds.batch_seeds(os.environ)
                )
            )
            for line in found:
                print(json.dumps(line))
            return 0
        results = os.environ.get(RESULTS_ENV)
        if not results:
            print(f"{RESULTS_ENV} is not set", file=sys.stderr)
            return 1
        run_checks(family, rest, repo, Path(results))
    except (oracles.StepFailed, RuntimeError, ValueError) as e:
        print(f"oracle: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
