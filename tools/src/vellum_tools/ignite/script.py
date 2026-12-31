"""The shared game recording and scenario check adapter, declared in
`ignite/checks/script.toml`.

Run from the repository's root as `python -m vellum_tools.ignite.script <verb> <family> ...`:

- `list <family> [card...]` prints one JSON line per check. For `script`, naming cards (by name
  or slug) lists only their moments. `IGNITE_GATE_PATHS`, the card files a gate's change edits,
  lists those cards beside the ones named. `script-fixtures` lists recordings from the checkout.
- `run <family> <check>...` runs the checks named and writes one JSON line per check that reached
  a verdict to the file named by `IGNITE_RESULTS`: `{"check", "outcome"}` and, for a failure,
  `message`. A check the tool ended without judging gets no line, so Ignite records it as
  `incomplete`.

The families:

- `script`: `vellum_cli script-check`, in a debug build (the `cli` product), where every
  script the session builds is held to the replay check and the rule invariants. One check per
  card, moment and seat. The moments of a card are what `vellum_cli
  specs-check --digests` lists, with each seat of a candidate whose play panicked, which is
  dropped from the moments and fails as a check of its own. Listing them plays every moment from both seats in the same
  debug build the check runs, and prints a digest of each play: every view the seat was shown,
  and the panic or failure that stopped it. Playing is deterministic, so a moment's check can
  only change its verdict when its digest does. The digest is the check's own input in place of
  the engine's files (`digest_inputs` in ignite/checks/script.toml), so an engine edit reruns
  only the checks of the moments whose play it changed.

  Ignite shares the listing's names and digests across machines. Each machine keeps the
  plays it generated, whether at listing or when running another machine's listing. Both
  commands generate every candidate of a selected card, even for one seat of one moment.
  A replay also supplies the digests a later listing needs for those cards. A listing keeps
  each card as it finishes, so a retry plays only the cards it had not finished.

- `script-fixtures`: each fixture's recording, from its human's seat. The listing names the
  card files of a fixed deck when it can account for their catalog dependencies. Other fixtures
  read the full registry. Each check keys and plays its own fixture definition.
"""

from __future__ import annotations

import hashlib
import json
import os
import re
import sqlite3
import subprocess
import sys
import tempfile
import time
from collections import Counter
from collections.abc import Callable, Iterable, Sequence
from contextlib import closing
from functools import cache as memoize
from pathlib import Path
from typing import Any

from .. import paths

RESULTS_ENV = "IGNITE_RESULTS"
CARDS = "engine/cards"
FIXTURES = "data/client/fixtures.json"
FIXTURE_FAMILY = "script-fixtures"
DECKS = "engine/crates/vellum_card_names/src/lib.rs"
STORE = "data/card-store.tsv"
SET_GROUPS = "data/set-groups.json"
DECK_CARD = r"\(\s*\d+\s*,\s*names::([A-Z][A-Z0-9_]*)\s*\)\s*,\s*"
# These definitions can enlist cards or tokens beyond the starting lists. Token printing
# lookup can consult makers in the full registry, including makers outside the game.
CATALOG_DEPENDENCY: re.Pattern[str] = re.compile(
    r"\b(?:Meld|ChooseUnchosenCardCopy|may_cast_copy_of_unchosen|creating|tokens|include|macro_rules)\b"
)
# The seats of a card's moment, as `vellum_cli` names them.
SEATS = ("yours", "theirs")
# The longest message a result carries.
MESSAGE_LIMIT = 300
# How many cards one `specs-check` command of a listing plays. Playing all 24,198 takes over an
# hour, and Ignite ends a command that prints nothing for 40 minutes. A batch takes about a
# minute and loses little time waiting for its slowest card.
LISTING_BATCH = 200
# The files a play can read beyond the built CLI. Each fixture also reads its own row.
RUNTIME_DATA = (
    "data/card-store.tsv",
    "data/catalogs.json",
    "data/deck-printings.csv",
    "data/save-breaks.json",
    "data/set-groups.json",
    "data/supplements.json",
    "data/ui-conventions.json",
    "data/ui-timing.json",
    "data/words",
    "docs/sample-decks",
)


def slug(name: str) -> str:
    """A card name as `vellum_cli` writes it in a check's id (`specs::slug`): ASCII letters and
    digits lower-cased, runs of spaces and hyphens as one hyphen."""
    out = ""
    for c in name:
        if c.isascii() and c.isalnum():
            out += c.lower()
        elif c in " -" and out and not out.endswith("-"):
            out += "-"
    return out.rstrip("-")


def card_name(text: str) -> str | None:
    """The card named by the generated header of a card file: its first `//!` line holds the name
    and then the mana cost."""
    for line in text.splitlines():
        if line.startswith("//! "):
            return line[4:].split(" {", 1)[0].strip()
        if not line.startswith("//"):
            return None
    return None


def read_card_name(file: Path) -> str | None:
    return card_name(file.read_text(encoding="utf-8"))


def card_files(
    root: Path, read_name: Callable[[Path], str | None] = read_card_name
) -> dict[str, str]:
    """Each card's slug, mapped to the path of its file from `root`."""
    files: dict[str, str] = {}
    modules: dict[str, str] = {}
    for file in sorted((root / CARDS).glob("*/*/*.rs")):
        if name := read_name(file):
            path = file.relative_to(root).as_posix()
            files[slug(name)] = path
            # A split card's header starts with its first half. Its module is
            # spelled from the whole card name that the checker uses.
            modules[slug(file.stem.replace("_", " "))] = path
    return modules | files


def known_cards(
    root: Path,
    wanted: set[str],
    read_name: Callable[[Path], str | None] = read_card_name,
) -> set[str]:
    """The slugs of `wanted` that `card_files` holds. Only the files spelled like a wanted card
    are read, and every card file only when a card is not found that way. A module is nearly
    always spelled from its card's slug. The exception is an accented letter, which the slug
    drops and the module keeps unaccented (Dandân is `dandn` in `dandan.rs`)."""
    if not wanted:
        return set()
    missing = set(wanted)
    stems: list[tuple[str, Path]] = []
    for file in (root / CARDS).glob("*/*/*.rs"):
        name = slug(file.stem.replace("_", " "))
        if name in missing and read_name(file):
            missing.remove(name)
        else:
            stems.append((name, file))
    for want in sorted(missing):
        # `want` with up to two more letters, in the same order.
        spelled = re.compile(".{0,2}?".join([re.escape(c) for c in want]))
        for stem, file in stems:
            if len(want) < len(stem) <= len(want) + 2 and spelled.fullmatch(stem):
                if slug(read_name(file) or "") == want:
                    missing.remove(want)
                    break
    if missing:
        missing -= card_files(root, read_name).keys()
    return wanted - missing


# How a card's file names another card: a constant of a generated type, `Card`, `Printed` or
# `Token` (`Card::ManaCrypt`); a constant of a names module, `vellum_cards::names` or
# `printed::token` (`names::MANA_CRYPT`); or a string literal that is a card's whole name
# (`"Mana Crypt"`), since a card name is a `&str` a scenario may spell out.
CARD_REFERENCE: re.Pattern[str] = re.compile(
    r"\b(?:Card|Printed|Token)::([A-Z][A-Za-z0-9]*)\b"
    r"|\b(?:names|token)::([A-Z][A-Z0-9_]*)\b"
    r'|"([^"\\\n]{1,80})"'
)

# Where a card file's scenarios start: the generated card list reads them from
# `pub mod scenarios {` (`has_scenarios` in engine/crates/vellum_card_build/src/generate.rs).
SCENARIOS: re.Pattern[str] = re.compile(r"^\s*pub\s+mod\s+scenarios\s*\{", re.MULTILINE)


def letters(name: str) -> str:
    """A card name, a variant or a constant with everything but its letters and digits removed
    and lower-cased, which the three spellings of one card share."""
    return "".join(c.lower() for c in name if c.isascii() and c.isalnum())


# A Rust comment, or a literal that may hold `//` or `/*` without starting one. Block comments
# that nest are taken to their first `*/`.
COMMENT_OR_LITERAL: re.Pattern[str] = re.compile(
    r'\bb?r(#*)"[\s\S]*?"\1'  # a raw string
    r'|"(?:\\.|[^"\\])*"'  # a string
    r"|'(?:\\.|[^'\\])'"  # a character
    r"|//[^\n]*|/\*[\s\S]*?\*/"  # a comment
)


def code_only(text: str) -> str:
    """Rust source without its comments, doc comments included. A card a comment names is not
    one the scenarios play, and Ignite keeps the `recording-references` family's listing across a
    change that edits only comments (`listing_ignores_comments` in
    ignite/checks/recording-references.toml), so the inputs its checks list from `used_files`
    must not depend on them."""
    return COMMENT_OR_LITERAL.sub(
        lambda m: " " if m.group(0).startswith("/") else m.group(0), text
    )


def references(text: str) -> set[str]:
    """Every spelling in `text`'s code that may name a card, as `letters` writes it."""
    found = CARD_REFERENCE.findall(code_only(text))
    return {letters("".join(groups)) for groups in found} - {""}


def definition(text: str) -> str:
    """A card file without its scenarios: the part a scenario of another card plays."""
    found = SCENARIOS.search(text)
    return text[: found.start()] if found else text


def paths_by_letters(files: dict[str, str]) -> dict[str, str]:
    """Each card file by the spelling `references` gives its card."""
    return {letters(slug_): path for slug_, path in files.items()}


def used_files(
    root: Path,
    own: str,
    files: dict[str, str],
    by_letters: dict[str, str] | None = None,
    read_references: Callable[[Path, bool], set[str]] | None = None,
) -> list[str]:
    """Follow the card's scenarios and the definitions of the cards they use.

    A card used by a scenario can name further cards in its definition. Its own scenarios do
    not run. Callers listing many cards can share the spelling map and parsed references.
    """
    if by_letters is None:
        by_letters = paths_by_letters(files)

    def names(path: str, whole: bool) -> set[str]:
        file = root / path
        if read_references is not None:
            return read_references(file, whole)
        text = file.read_text(encoding="utf-8")
        return references(text if whole else definition(text))

    used = {files[own]}
    pending = [(files[own], True)]
    while pending:
        for reference in names(*pending.pop()):
            path = by_letters.get(reference)
            if path and path not in used:
                used.add(path)
                pending.append((path, False))
    return sorted(used)


def binary(root: Path) -> Path:
    """The debug `vellum_cli` the `engine-cli` product builds."""
    if target := os.environ.get("CARGO_TARGET_DIR"):
        name = "vellum_cli.exe" if os.name == "nt" else "vellum_cli"
        return Path(target) / "debug" / name
    return paths.built_program(root, "engine/target/debug/vellum_cli")


# `specs-check --digests` prints a seat's line after its moment's `ok` line:
# `digest <card> / <moment> / <seat> <hex>`, and for a candidate whose play panicked, which is
# not a moment, a `digest` line and then `panic <card> / <moment> / <seat> <text>`.
DIGEST: re.Pattern[str] = re.compile(r"^digest (\S+) / (\S+) / (\S+) ([0-9a-f]+)$")
PANIC: re.Pattern[str] = re.compile(r"^panic (\S+) / (\S+) / (\S+) (.*)$")


def digests(output: str) -> dict[str, str]:
    """Each moment and seat's digest from `specs-check --digests` output, by its check id
    without the `script:` prefix (`<card>/<moment>/<seat>`), in the order printed."""
    return {
        f"{m[1]}/{m[2]}/{m[3]}": m[4]
        for line in output.splitlines()
        if (m := DIGEST.match(line))
    }


def panics(output: str) -> dict[str, str]:
    """The panic each seat's play stopped at, by check id as in `digests`."""
    return {
        f"{m[1]}/{m[2]}/{m[3]}": clip(m[4])
        for line in output.splitlines()
        if (m := PANIC.match(line))
    }


class Plays:
    """A verifier's plays across checkouts and snapshots. No database lock spans a CLI call."""

    def __init__(self, root: Path) -> None:
        self.path: Path = paths.cache_root() / "ignite" / "script-plays.sqlite"
        self.path.parent.mkdir(parents=True, exist_ok=True)
        with binary(root).open("rb") as program:
            key = hashlib.file_digest(program, "sha256")
        key.update(Path(__file__).read_bytes())
        for entry in RUNTIME_DATA:
            path = root / entry
            files = sorted(path.rglob("*")) if path.is_dir() else [path]
            for file in files:
                if file.is_file():
                    key.update(file.relative_to(root).as_posix().encode() + b"\0")
                    with file.open("rb") as data:
                        key.update(hashlib.file_digest(data, "sha256").digest())
        self.key: str = key.hexdigest()
        with closing(sqlite3.connect(self.path, timeout=30)) as db:
            db.execute(
                "CREATE TABLE IF NOT EXISTS plays (build TEXT, name TEXT, value TEXT,"
                " PRIMARY KEY(build, name)) WITHOUT ROWID"
            )
            db.execute("CREATE TABLE IF NOT EXISTS builds (build TEXT UNIQUE)")

    def read(self, names: Iterable[str]) -> dict[str, Any]:
        found: dict[str, Any] = {}
        wanted = list(dict.fromkeys(names))
        with closing(sqlite3.connect(self.path, timeout=30)) as db:
            for start in range(0, len(wanted), 500):
                part = wanted[start : start + 500]
                marks = ",".join("?" * len(part))
                for name, value in db.execute(
                    f"SELECT name, value FROM plays WHERE build=? AND name IN ({marks})",
                    (self.key, *part),
                ):
                    found[name] = json.loads(value)
        return found

    def save(self, entries: dict[str, Any]) -> None:
        rows = [(self.key, name, json.dumps(value)) for name, value in entries.items()]
        with closing(sqlite3.connect(self.path, timeout=30)) as db, db:
            # Keep several train heads and their bases, without accumulating every past build.
            db.execute("INSERT OR REPLACE INTO builds VALUES (?)", (self.key,))
            for (old,) in db.execute(
                "SELECT build FROM builds ORDER BY rowid DESC LIMIT -1 OFFSET 8"
            ).fetchall():
                db.execute("DELETE FROM plays WHERE build=?", (old,))
                db.execute("DELETE FROM builds WHERE build=?", (old,))
            db.executemany("INSERT OR REPLACE INTO plays VALUES (?,?,?)", rows)


def reported_plays(output: str) -> dict[str, dict[str, Any]]:
    stopped = panics(output)
    return {
        check: {"digest": digest, "panic": stopped.get(check)}
        for check, digest in digests(output).items()
    }


def generate(
    root: Path, cards: Sequence[str], keep: Callable[[dict[str, Any]], None]
) -> None:
    """Play `cards`, passing each card's plays to `keep` as soon as `specs-check` has printed
    all of them (`played <card>`), so they outlive a command that fails or is stopped.
    """
    playing: dict[str, list[str]] = {card: [] for card in cards}
    output: list[str] = []
    # A file cannot fill up and block the child while only its standard output is being read.
    with tempfile.TemporaryFile("w+") as errors:
        with subprocess.Popen(
            [str(binary(root)), "specs-check", "--digests", *cards],
            cwd=root / "engine",
            stdout=subprocess.PIPE,
            stderr=errors,
            text=True,
        ) as child:
            try:
                stdout = child.stdout
                assert stdout is not None
                for line in stdout:
                    output.append(line)
                    if found := DIGEST.match(line.rstrip("\n")) or PANIC.match(
                        line.rstrip("\n")
                    ):
                        playing[found[1]].append(line)
                    elif line.startswith("played "):
                        card = line.removeprefix("played ").strip()
                        keep({card: reported_plays("".join(playing.pop(card)))})
            except BaseException:
                child.kill()
                raise
        errors.seek(0)
        if child.returncode != 0 or playing:
            raise RuntimeError(f"specs-check failed:\n{''.join(output)}{errors.read()}")


def moments(root: Path, cards: Sequence[str]) -> dict[str, str]:
    """The digest of each check of `cards`, or of every card with a file if none is named. The
    panics of dropped candidates come after all ordinary moments, as the CLI prints them.

    Each card is kept as soon as it has played, so a listing that failed or was stopped plays
    only its unfinished cards when it is tried again, however they then fall into batches.
    """
    cache: Plays = Plays(root)
    wanted = list(dict.fromkeys(cards))
    if not wanted:
        full = cache.read([":all"])
        if ":all" in full:
            return full[":all"]
        wanted = every_card(root)
    groups: dict[str, Any] = cache.read(wanted)
    missing = [card for card in wanted if card not in groups]
    started = time.monotonic()
    for start in range(0, len(missing), LISTING_BATCH):
        batch = missing[start : start + LISTING_BATCH]
        # Printed before the batch plays, so the log of a hung listing names the cards to look
        # at. Ignite reads the checks from standard output and restarts its hang limit at any
        # output.
        print(
            f"playing cards {start + 1} to {start + len(batch)} of {len(missing)}:"
            f" {batch[0]} to {batch[-1]}",
            file=sys.stderr,
            flush=True,
        )

        def keep(card: dict[str, Any]) -> None:
            cache.save(card)
            groups.update(card)

        generate(root, batch, keep)
    if missing:
        print(
            f"specs-check --digests: played {len(missing)} cards, "
            f"reused {len(wanted) - len(missing)}, elapsed {time.monotonic() - started:.1f}s",
            file=sys.stderr,
        )
    listing = {
        check: play["digest"]
        for failed in (False, True)
        for card in wanted
        for check, play in groups[card].items()
        if (play["panic"] is not None) == failed
    }
    if not cards:
        cache.save({":all": listing})
    return listing


def fixed_decks(source: str) -> dict[str, set[str] | None]:
    """Index the literal lists `fixture::start_decks` deals in one pass over each form."""
    names = {"forgetful-fish": "FORGETFUL_FISH"}
    for key, name in re.findall(
        r'"([^"\n]*)"\s*=>\s*Some\(NamedDeck\s*\{\s*'
        r"list:\s*([A-Z][A-Z0-9_]*)\s*,\s*shared:\s*false\s*,",
        source,
    ):
        names.setdefault(key, name)
    wanted = set(names.values())
    lists: dict[str, set[str] | None] = {}
    for name, cards in re.findall(
        r"\bpub const ([A-Z][A-Z0-9_]*):\s*&\[\(u8,\s*&str\)\]\s*=\s*&\[(.*?)\];",
        source,
        re.DOTALL,
    ):
        if name in wanted and name not in lists:
            lists[name] = (
                set(re.findall(DECK_CARD, cards))
                if re.fullmatch(rf"\s*(?:{DECK_CARD})+", cards)
                else None
            )
    return {key: lists.get(name) for key, name in names.items()}


def fixed_fixture_cards(
    root: Path, fixtures: list[dict[str, Any]]
) -> dict[str, list[str]]:
    """The card files of fixtures with fully resolved fixed decks and no catalog lookup."""
    from .. import card_files as registry, card_store, set_groups

    if not all((root / path).is_file() for path in (DECKS, STORE, SET_GROUPS)):
        return {}
    source = code_only((root / DECKS).read_text())
    deck_cards: dict[str, set[str] | None] = fixed_decks(source)
    groups: set_groups.SetGroups = set_groups.SetGroups(
        set_groups.load(root / SET_GROUPS)
    )
    fixed: dict[str, list[str]] = {}
    store: card_store.Store = card_store.Store(root / STORE)
    with store:
        constants: dict[str, tuple[str, ...]] = registry.Inventory(store).spellings()

        @memoize
        def has_fixed_source(path: Path) -> bool:
            # Store aliases can map different constants to the same source file.
            file = root / path
            if not file.is_file():
                return False
            text = file.read_text()
            return not CATALOG_DEPENDENCY.search(text) or not CATALOG_DEPENDENCY.search(
                code_only(text)
            )

        @memoize
        def card_input(constant: str) -> str | None:
            names = constants.get(constant.lower(), ())
            record = store.card(names[0]) if len(names) == 1 else None
            if record is None or record.get("layout") == "meld":
                return None
            try:
                path = groups.card_path(record, Path(CARDS))
            except (LookupError, ValueError):
                return None
            return path.as_posix() if has_fixed_source(path) else None

        @memoize
        def pair_inputs(first: str, second: str) -> tuple[str, ...] | None:
            left, right = deck_cards.get(first), deck_cards.get(second)
            if left is None or right is None:
                return None
            inputs: set[str] = set()
            for constant in left | right:
                path = card_input(constant)
                if path is None:
                    return None
                inputs.add(path)
            return tuple(sorted(inputs))

        for fixture in fixtures:
            decks = fixture.get("decks")
            if (
                fixture.get("board") is not None
                or not isinstance(decks, list)
                or len(decks) != 2
            ):
                continue
            if any(not isinstance(deck, str) or ":" in deck for deck in decks):
                continue
            if "forgetful-fish" in decks and decks[0] != decks[1]:
                continue
            # Coverage is the union of the two decks, whichever seats play them.
            if (inputs := pair_inputs(*sorted(decks))) is not None:
                fixed[fixture["name"]] = list(inputs)
    return fixed


def unique_fields(fields: list[tuple[str, Any]]) -> dict[str, Any]:
    result = dict(fields)
    if len(result) != len(fields):
        raise ValueError("duplicate field in fixture definitions")
    return result


def fixture_definitions(root: Path) -> list[dict[str, Any]]:
    # Check duplicate JSON fields before re-encoding rows for the Rust decoder.
    return json.loads(
        (root / FIXTURES).read_text(encoding="utf-8"), object_pairs_hook=unique_fields
    )["fixtures"]


def fixture_check_name(fixture: dict[str, Any]) -> str:
    # A game is seen from the seat its `until` stop names, seat 0 by default.
    seat = re.search(r"seat (\d+)", fixture.get("until") or "")
    view = SEATS[1] if seat and seat[1] != "0" else SEATS[0]
    return f"{FIXTURE_FAMILY}:fixtures/{fixture['name']}/{view}"


def fixture_digest(fixture: dict[str, Any]) -> str:
    return hashlib.sha256(json.dumps(fixture, sort_keys=True).encode()).hexdigest()


def fixture_checks(root: Path) -> list[dict[str, Any]]:
    """List each recording from its human's seat, without building the CLI."""
    fixtures = fixture_definitions(root)
    fixed = fixed_fixture_cards(root, fixtures)
    counts = Counter(fixture["name"] for fixture in fixtures)
    out: list[dict[str, Any]] = []
    for fixture in fixtures:
        name = fixture["name"]
        check: dict[str, Any] = {"check": fixture_check_name(fixture)}
        if counts[name] == 1:
            check["digest"] = fixture_digest(fixture)
            check["inputs"] = fixed.get(name, [CARDS])
        else:
            # The CLI can record multiple definitions with the same name and seat.
            check["inputs"] = [FIXTURES, CARDS]
        out.append(check)
    return out


def script_checks(root: Path, cards: Sequence[str]) -> list[dict[str, Any]]:
    wanted = [slug(c) for c in cards]
    files = known_cards(root, set(wanted))
    unknown = [c for c in wanted if c not in files]
    if unknown:
        raise ValueError(f"no card file for {', '.join(unknown)}")
    return [
        {"check": f"script:{check}", "digest": digest}
        for check, digest in moments(root, wanted).items()
    ]


def clip(text: str) -> str:
    text = " ".join(text.split())
    return text if len(text) <= MESSAGE_LIMIT else text[: MESSAGE_LIMIT - 1] + "…"


def append(results: Path, lines: Iterable[dict[str, Any]]) -> None:
    with results.open("a") as out:
        for line in lines:
            out.write(json.dumps(line) + "\n")


def failures(output: str) -> dict[str, str]:
    """The panic text of each check `script-check` printed as `FAILED: <check>` followed by
    indented lines."""
    found: dict[str, list[str]] = {}
    current: list[str] | None = None
    for line in output.splitlines():
        if line.startswith("FAILED: "):
            current = found.setdefault(line[len("FAILED: ") :], [])
        elif current is not None and line.startswith("    "):
            current.append(line.strip())
        else:
            current = None
    return {check: clip(" ".join(lines)) for check, lines in found.items()}


def run_script(
    names: Sequence[str], root: Path, results: Path, family: str = "script"
) -> None:
    """Report only this batch, keeping the other seats and moments for subsequent batches."""
    if not names:
        return
    cache = Plays(root)
    keys = {name: name for name in names}
    fixtures: list[dict[str, Any]] = []
    if family == FIXTURE_FAMILY:
        fixtures = [
            row for row in fixture_definitions(root) if fixture_check_name(row) in keys
        ]
        for row in fixtures:
            # Include every matching row, even for duplicate names.
            keys[fixture_check_name(row)] += ":" + fixture_digest(row)
    known = cache.read(keys.values())
    if family == "script":
        groups = cache.read(
            name.removeprefix("script:").split("/", 1)[0] for name in names
        )
        for name in names:
            check = name.removeprefix("script:")
            play = groups.get(check.split("/", 1)[0], {}).get(check)
            if play is not None and name not in known:
                result = {"check": name, "outcome": "pass"}
                if play["panic"] is not None:
                    result.update(outcome="fail", message=play["panic"])
                known[name] = result
    missing = [name for name in names if keys[name] not in known]
    if missing:
        selected = set(missing)
        rows = [row for row in fixtures if fixture_check_name(row) in selected]
        lines, completed, played = replay(missing, root, family, rows)
        # A failure before the first view has no moment to attach it to. Never cache
        # the other results of a command with such a failure.
        unexpected = [line for line in lines if line["check"].endswith(":unwatched")]
        fresh = {keys.get(line["check"], line["check"]): line for line in lines}
        if completed and not unexpected and (fresh or played):
            cache.save({**fresh, **played})
        known.update(fresh)
        append(results, unexpected)
    append(results, (known[keys[name]] for name in names if keys[name] in known))


def replay(
    names: Sequence[str], root: Path, family: str, fixtures: list[dict[str, Any]]
) -> tuple[list[dict[str, Any]], bool, dict[str, dict[str, Any]]]:
    with tempfile.TemporaryDirectory() as scratch:
        scratch_results = Path(scratch) / "results.jsonl"
        # Only recordings need definitions. A card replay reads none of the fixture file.
        definitions = Path(scratch) / "fixtures.json"
        definitions.write_text(json.dumps({"fixtures": fixtures}), encoding="utf-8")
        filters = [n.removeprefix(f"{family}:") for n in names]
        env = {**os.environ, "VELLUM_CHECK_RESULTS": str(scratch_results)}
        if family == "script":
            # script-check generates a whole card before filtering its output.
            filters = list(dict.fromkeys(check.split("/", 1)[0] for check in filters))
            env["VELLUM_CHECK_DIGESTS"] = "1"
        done = subprocess.run(
            [str(binary(root)), "script-check", str(definitions), *filters],
            cwd=root / "engine",
            env=env,
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
        )
        panics = failures(done.stdout)
        if not scratch_results.exists():
            # No check was judged, so Ignite records them all as `incomplete`. The run's log
            # is the only place that can say why.
            sys.stderr.write(done.stdout + done.stderr)
            return [], False, {}
        lines: list[dict[str, Any]] = []
        for text in scratch_results.read_text().splitlines():
            line = json.loads(text)
            result: dict[str, Any] = {
                "check": f"{family}:{line['check'].removeprefix('script:')}",
                "outcome": line["outcome"],
            }
            if line["outcome"] == "fail":
                result["message"] = panics.get(line["check"], "failed")
            lines.append(result)
        # The CLI exits with status 1 after reporting a failed check. A crash or
        # interruption can leave partial output that must never satisfy a later run.
        failed = any(line["outcome"] == "fail" for line in lines)
        completed = done.returncode == int(failed)
        played: dict[str, dict[str, Any]] = {}
        if completed and family == "script":
            confirmed = {
                line.removeprefix("played ")
                for line in done.stdout.splitlines()
                if line.startswith("played ")
            }
            played = {card: {} for card in confirmed.intersection(filters)}
            for check, play in reported_plays(done.stdout).items():
                card = check.split("/", 1)[0]
                if card in played:
                    played[card][check] = play
        return lines, completed, played


def every_card(root: Path) -> list[str]:
    """Every card with a file, in the order of the registry the build generates from them."""
    from .. import card_files as registry

    files = [file.relative_to(root) for file in registry.files(root / CARDS)]
    if any(not registry.FILE.fullmatch(file.as_posix()) for file in files):
        raise ValueError("card inventory must list card paths")
    return resolved_cards(root, files, whole=True)


def edited_cards(root: Path, encoded: str) -> list[str]:
    """Resolve the gate's edited modules just as the build does, including split cards."""
    from .. import card_files as registry

    edited = json.loads(encoded)
    if not isinstance(edited, list) or any(
        not isinstance(p, str) or not registry.FILE.fullmatch(p) for p in edited
    ):
        raise ValueError("IGNITE_GATE_PATHS must list card paths")
    return resolved_cards(root, [Path(path) for path in dict.fromkeys(edited)])


def resolved_cards(root: Path, files: list[Path], *, whole: bool = False) -> list[str]:
    from .. import card_files as registry, card_store

    if not files:
        return []
    for file in files:
        if not (root / file).is_file():
            raise ValueError(f"cannot identify the edited card {file.as_posix()}")
    with card_store.Store(root / STORE) as store:
        names = registry.Inventory(store).names(files, whole=whole)
    cards: list[str] = []
    for file, name in zip(files, names, strict=True):
        if not name:
            raise ValueError(f"cannot identify the edited card {file.as_posix()}")
        cards.append(slug(name))
    return cards


def main(argv: Sequence[str]) -> int:
    root = Path.cwd()
    if (
        len(argv) < 2
        or argv[0] not in ("list", "run")
        or argv[1] not in ("script", FIXTURE_FAMILY)
    ):
        print(__doc__, file=sys.stderr)
        return 1
    verb, family, *rest = argv
    if verb == "list":
        if family == FIXTURE_FAMILY:
            for line in fixture_checks(root):
                print(json.dumps(line))
            return 0
        if (selected := os.environ.get("IGNITE_GATE_PATHS")) is not None:
            # The gate names the cards of the checks it must run beside those the change edits.
            cards = [*edited_cards(root, selected), *map(slug, rest)]
            # An empty argument list asks for the moments of every card.
            if cards:
                for line in script_checks(root, list(dict.fromkeys(cards))):
                    print(json.dumps(line))
            return 0
        for line in script_checks(root, rest):
            print(json.dumps(line))
        return 0
    results = os.environ.get(RESULTS_ENV)
    if not results:
        print(f"{RESULTS_ENV} is not set", file=sys.stderr)
        return 1
    run_script(rest, root, Path(results), family)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
