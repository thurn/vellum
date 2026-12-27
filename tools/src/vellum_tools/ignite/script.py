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

  The listing's play of a moment is the play its check judges: `script-check` generates the
  card's moments with the same function, in the same build. So the listing keeps what each play
  ended in beside the binary (`LISTING`), and `run` answers a moment's check from it when the
  binary and the data files it reads are the ones the listing played with. Without that, each
  moment whose digest changed was played a second time to reach the verdict its listing had
  already seen. Fixture checks, and a moment the kept listing does not hold, still run
  `script-check`.

- `script-fixtures`: each fixture's recording, from its human's seat. The listing names the
  card files of a fixed deck when it can account for their catalog dependencies. Other fixtures
  read the full registry. Each check keys and plays its own fixture definition.
"""

from __future__ import annotations

import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
from collections import Counter
from collections.abc import Callable, Iterable, Sequence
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
# The file beside the debug `vellum_cli` where a listing keeps what each moment's play ended in.
LISTING = "script-listing.json"
# The data files in `digest_inputs` of ignite/checks/script.toml that the program may read
# at run time. The listing also tracks the size and modification time of the binary that
# Cargo builds from the other inputs, the crates and their build configuration.
RUNTIME_DATA = (
    "data/card-store.tsv",
    "data/catalogs.json",
    "data/deck-printings.csv",
    "data/save-breaks.json",
    "data/set-groups.json",
    "data/ui-conventions.json",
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


def kept_listing(root: Path) -> Path:
    """The file a listing keeps its plays in. It is in the checkout even when `binary` is
    Ignite's copy, because the copy is deleted once a newer build replaces it."""
    target = Path(os.environ.get("CARGO_TARGET_DIR", root / "engine" / "target"))
    return target / "debug" / LISTING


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


def played_with(root: Path) -> str | None:
    """What a listing's plays depend on beyond the moments' names: the debug `vellum_cli`'s size
    and modification time, and a hash of every file under `RUNTIME_DATA`. None when there is no
    binary."""
    try:
        built = binary(root).stat()
    except FileNotFoundError:
        return None
    data = hashlib.sha256()
    for entry in RUNTIME_DATA:
        path = root / entry
        files = sorted(path.rglob("*")) if path.is_dir() else [path]
        for file in files:
            if file.is_file():
                data.update(file.relative_to(root).as_posix().encode() + b"\0")
                data.update(file.read_bytes())
    return f"{built.st_size}:{built.st_mtime_ns}:{data.hexdigest()}"


def keep_listing(root: Path, plays: dict[str, dict[str, Any]]) -> None:
    """Keeps `plays` for `run`, with the plays of other cards that a listing
    of the same build kept before."""
    key = played_with(root)
    if key is None:
        return
    path = kept_listing(root)
    kept = load_listing(root, key)
    scratch = path.with_name(f"{LISTING}.{os.getpid()}")
    scratch.write_text(json.dumps({"played_with": key, "plays": kept | plays}))
    scratch.replace(path)


def load_listing(root: Path, key: str | None = None) -> dict[str, dict[str, Any]]:
    """The plays a listing kept with this build and data, by check id without `script:`;
    empty when there are none or they were kept with another."""
    key = key or played_with(root)
    try:
        kept = json.loads(kept_listing(root).read_text())
    except (FileNotFoundError, json.JSONDecodeError):
        return {}
    return kept["plays"] if key and kept.get("played_with") == key else {}


def moments(root: Path, cards: Sequence[str]) -> dict[str, str]:
    """The digest of each moment and seat `specs-check` lists for `cards`, every card if none,
    and of each candidate's seat whose play panicked, by `<card>/<moment>/<seat>`. What each
    play ended in is kept for `run`. A failure to run raises, which leaves the family
    `incomplete`."""
    done = subprocess.run(
        [str(binary(root)), "specs-check", "--digests", *cards],
        cwd=root / "engine",
        capture_output=True,
        text=True,
    )
    if done.returncode != 0:
        raise RuntimeError(f"specs-check failed:\n{done.stdout}{done.stderr}")
    found = digests(done.stdout)
    stopped = panics(done.stdout)
    keep_listing(
        root,
        {
            check: {"digest": digest, "panic": stopped.get(check)}
            for check, digest in found.items()
        },
    )
    return found


def fixed_deck(source: str, key: str) -> set[str] | None:
    """Read the literal lists `fixture::start_decks` deals. Other Rust expressions stay broad."""
    if key == "forgetful-fish":
        deck = "FORGETFUL_FISH"
    else:
        arm = re.search(
            rf'"{re.escape(key)}"\s*=>\s*Some\(NamedDeck\s*\{{\s*'
            r"list:\s*([A-Z][A-Z0-9_]*)\s*,\s*shared:\s*false\s*,",
            source,
        )
        if arm is None:
            return None
        deck = arm[1]
    found = re.search(
        rf"\bpub const {deck}:\s*&\[\(u8,\s*&str\)\]\s*=\s*&\[(.*?)\];",
        source,
        re.DOTALL,
    )
    if found is None or not re.fullmatch(rf"\s*(?:{DECK_CARD})+", found[1]):
        return None
    return set(re.findall(DECK_CARD, found[1]))


def fixed_fixture_cards(
    root: Path, fixtures: list[dict[str, Any]]
) -> dict[str, list[str]]:
    """The card files of fixtures with fully resolved fixed decks and no catalog lookup."""
    from .. import card_files as registry, card_store, set_groups

    if not all((root / path).is_file() for path in (DECKS, STORE, SET_GROUPS)):
        return {}
    source = code_only((root / DECKS).read_text())
    groups = set_groups.SetGroups(set_groups.load(root / SET_GROUPS))
    fixed: dict[str, list[str]] = {}
    with card_store.Store(root / STORE) as store:
        constants = registry.spelled(store.path)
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
            lists = [fixed_deck(source, deck) for deck in decks]
            if any(deck is None for deck in lists):
                continue
            inputs: set[str] = set()
            for constant in {name for deck in lists if deck for name in deck}:
                names = constants.get(constant.lower(), ())
                record = store.card(names[0]) if len(names) == 1 else None
                if record is None or record.get("layout") == "meld":
                    break
                try:
                    path = groups.card_path(record, Path(CARDS))
                except (LookupError, ValueError):
                    break
                file = root / path
                if not file.is_file():
                    # Ignite cannot key a literal path that has no tracked file.
                    break
                if CATALOG_DEPENDENCY.search(code_only(file.read_text())):
                    break
                inputs.add(path.as_posix())
            else:
                fixed[fixture["name"]] = sorted(inputs)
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
            check["digest"] = hashlib.sha256(
                json.dumps(fixture, sort_keys=True).encode()
            ).hexdigest()
            check["inputs"] = fixed.get(name, [CARDS])
        else:
            # The CLI can record multiple definitions with the same name and seat.
            check["inputs"] = [FIXTURES, CARDS]
        out.append(check)
    return out


def script_checks(root: Path, cards: Sequence[str]) -> list[dict[str, Any]]:
    files = card_files(root)
    wanted = [slug(c) for c in cards]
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


def answered(
    names: Sequence[str], root: Path
) -> tuple[list[dict[str, Any]], list[str]]:
    """The results of the moment checks among `names` that a kept listing played with this
    build, a failure with its panic text, and the checks left to run."""
    plays = load_listing(root)
    lines: list[dict[str, Any]] = []
    rest: list[str] = []
    for name in names:
        play = plays.get(name.removeprefix("script:"))
        if play is None:
            rest.append(name)
        elif play["panic"] is None:
            lines.append({"check": name, "outcome": "pass"})
        else:
            lines.append({"check": name, "outcome": "fail", "message": play["panic"]})
    return lines, rest


def run_script(
    names: Sequence[str], root: Path, results: Path, family: str = "script"
) -> None:
    """Answers the moment checks a kept listing played (`answered`), and runs the rest through
    `script-check`, which writes its own result lines to a scratch file; they are copied on
    without its `seconds`, a failure with its panic text.
    """
    known, names = answered(names, root) if family == "script" else ([], names)
    append(results, known)
    if not names:
        return
    with tempfile.TemporaryDirectory() as scratch:
        scratch_results = Path(scratch) / "results.jsonl"
        definitions = root / FIXTURES
        if family == FIXTURE_FAMILY:
            # A fixture's replay reads only the definition that its check keys.
            selected = set(names)
            fixtures = [
                fixture
                for fixture in fixture_definitions(root)
                if fixture_check_name(fixture) in selected
            ]
            definitions = Path(scratch) / "fixtures.json"
            definitions.write_text(json.dumps({"fixtures": fixtures}), encoding="utf-8")
        done = subprocess.run(
            [
                str(binary(root)),
                "script-check",
                str(definitions),
                *[n.removeprefix(f"{family}:") for n in names],
            ],
            cwd=root / "engine",
            env={**os.environ, "VELLUM_CHECK_RESULTS": str(scratch_results)},
            stdin=subprocess.DEVNULL,
            capture_output=True,
            text=True,
        )
        panics = failures(done.stdout)
        if not scratch_results.exists():
            # No check was judged, so Ignite records them all as `incomplete`. The run's log
            # is the only place that can say why.
            sys.stderr.write(done.stdout + done.stderr)
            return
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
        append(results, lines)


def edited_cards(root: Path, encoded: str) -> list[str]:
    """Resolve the gate's edited modules just as the build does, including split cards."""
    from .. import card_files as registry, card_store

    edited = json.loads(encoded)
    if not isinstance(edited, list) or any(
        not isinstance(p, str) or not registry.FILE.fullmatch(p) for p in edited
    ):
        raise ValueError("IGNITE_GATE_PATHS must list card paths")
    if not edited:
        return []
    cards: list[str] = []
    with card_store.Store(root / "data/card-store.tsv") as store:
        for path in dict.fromkeys(edited):
            file = root / path
            name = registry.name_of(file, store)
            if not name or not file.is_file():
                raise ValueError(f"cannot identify the edited card {path}")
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
            # An empty argument list asks specs-check to play every moment.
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
