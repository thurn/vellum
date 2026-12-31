"""Validate audit ledgers for Scryfall rulings, judge questions and rules examples."""

from __future__ import annotations

import hashlib
import http.client
import json
import re
from collections.abc import Iterable
from pathlib import Path
from typing import cast
from urllib.parse import urlsplit

from . import card_names, card_store, paths, scryfall, set_groups, system, vocabulary

Json = card_store.Json
Key = tuple[str, str]

LEDGER: Path = paths.REPO / "data" / "rulings-ledger.json"
GROUPS: Path = paths.REPO / "data" / "rulings-groups.json"
# The rulings skipped because games have two players before the check refused that reason: the
# hashes of each card's. Remove a ruling when its ledger entry changes. Never add one.
SKIPPED_FOR_TWO_PLAYERS: Path = paths.REPO / "data" / "rulings-two-player.json"
LIBRARY_DIR = "engine/crates/vellum_cards/src/library"
LIBRARY: Path = paths.REPO / LIBRARY_DIR
JUDGE_QUESTIONS = "data/judge-questions.json"
RULES_EXAMPLES = "data/rules-examples.json"
# The ledgers of examined XMage tests, one file per test folder (`xmage_tests.py`).
XMAGE_TESTS = "data/xmage-tests"
# The dispositions of an XMage test that only the command writes, and those of a person or agent.
XMAGE_WRITTEN = {"passes", "unsupported"}
XMAGE_DISPOSITIONS: set[str] = XMAGE_WRITTEN | {
    "scenario",
    "failing",
    "disputed",
    "harness",
}
DISPOSITIONS = {
    "scenario",
    "covered",
    "untestable",
    "failing",
    "waiting",
    "unconfirmed",
}
HASH: re.Pattern[str] = re.compile(r"[0-9a-f]{12}")
DISPOSITION_MESSAGE = f"needs exactly one of {', '.join(sorted(DISPOSITIONS))}"
IDENTITY = {"published_at", "hash"}
# A reason that skips a ruling because games have two players or no commander. Games seat up to
# six and Commander is implemented, so a three-seat scenario can play such a ruling
# (`library/multiplayer.rs`).
TWO_PLAYERS: re.Pattern[str] = re.compile(
    r"\b(?:two|2)[- ](?:players?|seats?)\b|\bno commanders?\b"
    r"|\bnot (?:support|implement|built|use)\b[^.]*\bcommander\b"
    r"|\bcommander\b[^.]*\b(?:not (?:built|supported|implemented|use)|outside)\b",
    re.IGNORECASE,
)
# Teams are not implemented, so a ruling about them is untestable whatever the player count.
TEAMS: re.Pattern[str] = re.compile(r"two-headed giant|teammate", re.IGNORECASE)
SCENARIO_BUILDER: re.Pattern[str] = re.compile(
    r"\bfn\s+(\w+)\s*\(\s*name:\s*&'static str\b[^)]*\)\s*->\s*Scenario\b"
)
RUST_STRING: re.Pattern[str] = re.compile(
    r'(?:"(?:[^"\\]|\\.)*"|r(?P<hashes>#*)"(?P<raw>.*?)"(?P=hashes))', re.S
)


def digest(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8")).hexdigest()[:12]


def key(ruling: Json) -> Key:
    return str(ruling["published_at"]), digest(str(ruling["comment"]))


def group_key(ruling: Json, names: Iterable[str]) -> str:
    """The first 12 hex digits of the SHA-256 of the ruling's text with the card's own names
    (longest first, as `render_diff.context_of` gives them) replaced by `~`."""
    return hashlib.sha256(self_text(ruling, names).encode("utf-8")).hexdigest()[:12]


def self_text(ruling: Json, names: Iterable[str]) -> str:
    text = str(ruling["comment"])
    for name in sorted(names, key=len, reverse=True):
        text = text.replace(name, "~")
    return text


def card_names_of(record: Json) -> list[str]:
    """The names a ruling on `record` may call the card, by `render_diff.context_of`."""
    from . import (
        render_diff,
    )  # imported here: render_diff imports card, which imports this

    faces = [str(face["name"]) for face in cast(list[Json], record.get("faces", []))]
    legendary = any(
        re.search(r"\bLegendary\b", str(face.get("type_line", "")))
        for face in cast(list[Json], record.get("faces", []))
    )
    return list(
        render_diff.context_of(str(record["name"]), faces, legendary=legendary).names
    )


def load_groups(path: Path) -> dict[str, Json]:
    if not path.is_file():
        return {}
    found: object = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(found, dict):
        raise ValueError("the groups file must be an object keyed by group key")
    return cast(dict[str, Json], found)


def group_problems(groups: dict[str, Json], scenario_names: set[str]) -> list[str]:
    """Report malformed group entries and `covered` names that no library scenario has."""
    found: list[str] = []
    for digest, entry in groups.items():
        where = f"rulings-groups.json {digest}"
        if not re.fullmatch(r"[0-9a-f]{12}", digest) or not isinstance(entry, dict):
            found.append(f"{where} needs a 12-digit hex key and an object")
            continue
        words = entry.get("text")
        if not isinstance(words, str) or not words.strip():
            found.append(f"{where} needs the ruling's text")
        states = entry.keys() - {"text"}
        if len(states) != 1 or not states <= {"covered", "untestable"}:
            found.append(f"{where} needs exactly one of covered or untestable")
        elif "covered" in entry:
            if entry["covered"] not in scenario_names:
                found.append(
                    f"{where} names a missing library scenario {entry['covered']!r}"
                )
        else:
            reason = entry["untestable"]
            if not isinstance(reason, str) or not reason.strip():
                found.append(f"{where} needs an untestable reason")
    return found


def groups(
    bulk: Path,
    ledger_path: Path = LEDGER,
    groups_path: Path = GROUPS,
    store_path: Path = card_store.STORE,
    cards: Path = set_groups.CARDS,
    top: int = 40,
) -> Json:
    """Group the rulings of every marked card file (a Phase draft nobody has read) by their
    text with the card's name replaced by `~`. A group is covered when `groups_path` holds its
    key, or when an audited card's finished ledger entry belongs to a ruling with its key.
    """
    from .card_ingest import marker

    marked = marker.drafts(cards, store_path)
    ledger = load(ledger_path) if ledger_path.is_file() else {}
    held = load_groups(groups_path)
    members: dict[str, set[str]] = {}
    text: dict[str, str] = {}
    covered_keys = set(held)
    with card_store.Store(store_path) as store:
        records = {name: store.card(name) for name in sorted(set(marked) | set(ledger))}
    wanted = {str(r["oracle_id"]) for r in records.values() if r is not None}
    found = from_bulk(bulk, wanted)
    for name, record in records.items():
        if record is None:
            continue
        names = card_names_of(record)
        rulings = found[str(record["oracle_id"])]
        if name in marked:
            for ruling in rulings:
                digest = group_key(ruling, names)
                members.setdefault(digest, set()).add(name)
                text.setdefault(digest, self_text(ruling, names))
        elif name in ledger:
            # An audited card: its finished ledger entries cover the group of their ruling.
            done = {
                (str(e["published_at"]), str(e["hash"]))
                for e in cast(list[Json], ledger[name])
                if any(e.get(k) for k in DISPOSITIONS)
            }
            covered_keys |= {group_key(r, names) for r in rulings if key(r) in done}
    sizes = {digest: len(cards) for digest, cards in members.items()}
    uncovered = sorted(
        (d for d in members if d not in covered_keys), key=lambda d: (-sizes[d], d)
    )
    return {
        "rulings": sum(sizes.values()),
        "groups": len(members),
        "covered_rulings": sum(sizes[d] for d in members if d in covered_keys),
        "single_card_rulings": sum(1 for d in members if sizes[d] == 1),
        "uncovered": [
            {"key": d, "cards": sorted(members[d]), "count": sizes[d], "text": text[d]}
            for d in uncovered
        ],
        "top": top,
    }


def report_groups(result: Json) -> str:
    top = int(result["top"])
    lines = [
        f"{result['rulings']} rulings, {result['groups']} groups, "
        f"{result['covered_rulings']} covered rulings",
        f"{result['single_card_rulings']} rulings are in a group of one card",
        f"the {top} largest uncovered groups:",
    ]
    for group in cast(list[Json], result["uncovered"])[:top]:
        lines.append(f"- {group['key']} ({group['count']} cards): {group['text']}")
    return "\n".join(lines)


def from_bulk(path: Path, oracle_ids: set[str]) -> dict[str, list[Json]]:
    """Read the bulk file once for all cards under audit, merging identical rulings."""
    found: dict[str, dict[Key, Json]] = {oracle_id: {} for oracle_id in oracle_ids}
    for ruling in scryfall.objects(path):
        oracle_id = str(ruling["oracle_id"])
        if oracle_id in found:
            found[oracle_id][key(ruling)] = ruling
    return {
        oracle_id: sorted(
            entries.values(), key=lambda ruling: str(ruling["published_at"])
        )
        for oracle_id, entries in found.items()
    }


def load(path: Path, keyed_by: str = "card name") -> dict[str, object]:
    ledger: object = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(ledger, dict):
        raise ValueError(
            f"{path.name}: the ledger must be an object keyed by {keyed_by}"
        )
    return cast(dict[str, object], ledger)


def indexed(entries: object) -> dict[Key, Json]:
    if not isinstance(entries, list):
        raise ValueError("expected a list of ruling entries")
    found: dict[Key, Json] = {}
    for index, entry in enumerate(entries, 1):
        if not isinstance(entry, dict):
            raise ValueError(f"entry {index} must be an object")
        fields = cast(Json, entry)
        date, digest = fields.get("published_at"), fields.get("hash")
        if (
            not isinstance(date, str)
            or not re.fullmatch(r"\d{4}-\d{2}-\d{2}", date)
            or not isinstance(digest, str)
            or not HASH.fullmatch(digest)
        ):
            raise ValueError(
                f"entry {index} needs a publication date and a 12-digit hex hash"
            )
        if (date, digest) in found:
            raise ValueError(f"{date} {digest} is listed twice")
        states = fields.keys() - IDENTITY
        if len(states) != 1 or not states <= DISPOSITIONS:
            raise ValueError(f"{date} {digest} {DISPOSITION_MESSAGE}")
        found[date, digest] = fields
    return found


def describe(ruling: Json, entry: Json | None, details: bool) -> str:
    """Show the state in a brief, with the identity and evidence in the dedicated command."""
    date, digest = key(ruling)
    identity = f"{date} {digest}" if details else date
    if entry is None:
        state = "unrecorded"
    else:
        disposition = next(iter(entry.keys() - IDENTITY))
        value = entry[disposition]
        if not value:
            state = f"{disposition} (unfinished)"
        elif details:
            evidence = (
                ", ".join(str(item) for item in value)
                if isinstance(value, list)
                else value
            )
            state = f"{disposition}: {evidence}"
        else:
            state = disposition
    return f"- {identity}: {ruling['comment']} [{state}]"


def append(path: Path, name: str, found: list[Json]) -> dict[Key, Json]:
    """Record only missing rulings and keep any evidence already entered for them."""
    with system.file_lock(paths.cache_root() / "rulings-ledger.lock"):
        ledger = load(path) if path.is_file() else {}
        entries = indexed(ledger.get(name, []))
        missing = [key(ruling) for ruling in found if key(ruling) not in entries]
        if missing:
            for date, digest in missing:
                entries[date, digest] = {
                    "published_at": date,
                    "hash": digest,
                    "untestable": "",
                }
            ledger[name] = list(entries.values())
            save(path, ledger)
    return entries


def save(path: Path, ledger: dict[str, object]) -> None:
    partial = path.with_suffix(".partial")
    partial.write_text(
        json.dumps(dict(sorted(ledger.items())), indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )
    partial.replace(path)


def scenarios(files: Iterable[Path]) -> set[str]:
    """Find literal scenario names without building Rust, including renames and local builders."""
    found: set[str] = set()
    for path in files:
        code, skeleton = card_names.lex_c_like(
            path.read_text(encoding="utf-8"), rust=True
        )
        builders = [
            r"\bScenario::new",
            r"\.titled",
            *(r"\b" + name for name in SCENARIO_BUILDER.findall(skeleton)),
        ]
        calls = re.compile(r"(?:" + "|".join(builders) + r")\s*\(")
        for call in calls.finditer(skeleton):
            literal = RUST_STRING.match(code[call.end() :].lstrip())
            if literal is None:
                continue
            raw = literal["raw"]
            found.add(raw if raw is not None else cast(str, json.loads(literal[0])))
    return found


def full_card(store: card_store.Store, name: object) -> Json | None:
    record = store.card(name) if isinstance(name, str) and name.strip() else None
    return record if record is not None and record["name"] == name else None


def evidence_problems(
    entry: Json,
    scenario_names: set[str],
    shared_coverage: set[str],
    store: card_store.Store,
) -> list[str]:
    if "scenario" in entry:
        names = entry["scenario"]
        if (
            not isinstance(names, list)
            or not names
            or not all(isinstance(name, str) and name.strip() for name in names)
        ):
            return ["needs a nonempty list of scenario names"]
        return [
            f"names a missing scenario {name!r}"
            for name in cast(list[str], names)
            if name not in scenario_names
        ]
    if "covered" in entry:
        evidence = entry["covered"]
        if not isinstance(evidence, str) or evidence not in shared_coverage:
            return [
                f"names an unknown vocabulary entry or library scenario {evidence!r}"
            ]
        return []
    if "waiting" in entry:
        names = entry["waiting"]
        if not isinstance(names, list) or not names:
            return ["needs a nonempty waiting list of card names"]
        return [
            f"waiting names {name!r}, which is not a full card name from the card store"
            for name in cast(list[object], names)
            if full_card(store, name) is None
        ]
    kind = next(iter(entry.keys() & DISPOSITIONS))
    reason = entry[kind]
    article = "a" if kind == "failing" else "an"
    return (
        []
        if isinstance(reason, str) and reason.strip()
        else [f"needs {article} {kind} reason"]
    )


def two_player_problems(
    ledger: dict[str, object], skipped: frozenset[tuple[str, str]]
) -> list[str]:
    """Each ruling called untestable because games have two players or no commander, unless
    `skipped` holds it, and each ruling in `skipped` whose entry no longer says so."""
    relying: set[tuple[str, str]] = set()
    for name, entries in ledger.items():
        for entry in cast(list[object], entries) if isinstance(entries, list) else []:
            reason = (
                cast(Json, entry).get("untestable") if isinstance(entry, dict) else ""
            )
            if (
                isinstance(reason, str)
                and TWO_PLAYERS.search(reason)
                and not TEAMS.search(reason)
            ):
                relying.add((name, str(cast(Json, entry).get("hash"))))
    return [
        f"{name}: {digest} is untestable only in a game of two players without commanders: "
        "write a three-seat scenario (library/multiplayer.rs), or give the true reason"
        for name, digest in sorted(relying - skipped)
    ] + [
        f"{name}: {digest} no longer relies on two players: remove it from "
        f"data/{SKIPPED_FOR_TWO_PLAYERS.name}"
        for name, digest in sorted(skipped - relying)
        if name in ledger
    ]


def problems(
    entries: dict[Key, Json],
    rulings: list[Json],
    scenario_names: set[str],
    shared_coverage: set[str],
    store: card_store.Store,
) -> list[str]:
    """Report missing and stale entries, unfinished evidence, and invalid references."""
    expected = {key(ruling) for ruling in rulings}
    found = [
        f"{date} {digest} has no entry"
        for date, digest in sorted(expected - entries.keys())
    ]
    for (date, digest), entry in entries.items():
        where = f"{date} {digest}"
        if (date, digest) not in expected:
            found.append(f"{where} matches no ruling")
        found.extend(
            f"{where} {error}"
            for error in evidence_problems(
                entry, scenario_names, shared_coverage, store
            )
        )
    return found


def audit(
    path: Path,
    bulk: Path,
    store_path: Path = card_store.STORE,
    cards: Path = set_groups.CARDS,
    library: Path = LIBRARY,
    groups_path: Path = GROUPS,
    *,
    library_names: set[str] | None = None,
    shared_coverage: set[str] | None = None,
) -> list[str]:
    ledger = load(path)
    if library_names is None:
        library_names = scenarios(library.rglob("*.rs"))
    found = group_problems(load_groups(groups_path), library_names)
    if shared_coverage is None:
        shared_coverage = library_names | {entry.name for entry in vocabulary.entries()}
    groups = set_groups.SetGroups()
    with card_store.Store(store_path) as store:
        records: dict[str, Json] = {}
        for name in ledger:
            record = full_card(store, name)
            if record is None:
                found.append(f"{name}: use the card's full name from the card store")
            else:
                records[name] = record
        if not records:
            return found
        from_scryfall = from_bulk(bulk, {str(r["oracle_id"]) for r in records.values()})
        for name, record in records.items():
            try:
                entries = indexed(ledger[name])
                card_file = groups.card_path(record, cards)
                card_names = scenarios([card_file]) if card_file.is_file() else set()
                errors = problems(
                    entries,
                    from_scryfall[str(record["oracle_id"])],
                    library_names | card_names,
                    shared_coverage,
                    store,
                )
            except (ValueError, LookupError) as error:
                errors = [str(error)]
            found.extend(f"{name}: {error}" for error in errors)
    return found


def question_url(url: str) -> bool:
    try:
        parsed = urlsplit(url)
        return (
            parsed.scheme in {"http", "https"}
            and parsed.hostname
            in {
                "cranialinsertion.com",
                "www.cranialinsertion.com",
                "magic.wizards.com",
                "rulesguru.org",
                "www.rulesguru.org",
                "rulesguru.net",
                "www.rulesguru.net",
            }
            and parsed.username is None
            and not any(char.isspace() for char in url)
        )
    except ValueError:
        return False


def by_hash(entries: object, metadata: set[str]) -> dict[str, Json]:
    if not isinstance(entries, list) or not entries:
        raise ValueError("expected a nonempty list of entries")
    found: dict[str, Json] = {}
    for index, entry in enumerate(entries, 1):
        if not isinstance(entry, dict):
            raise ValueError(f"entry {index} must be an object")
        fields = cast(Json, entry)
        digest = fields.get("hash")
        if not isinstance(digest, str) or not HASH.fullmatch(digest):
            raise ValueError(f"entry {index} needs a 12-digit lowercase hex hash")
        if digest in found:
            raise ValueError(f"{digest} is listed twice")
        states = fields.keys() - metadata - {"hash", "cards"}
        if len(states) != 1 or not states <= DISPOSITIONS:
            raise ValueError(f"{digest} {DISPOSITION_MESSAGE}")
        found[digest] = fields
    return found


class RulesUnavailable(OSError):
    """The pinned rules could not be fetched into the machine's cache."""


def pinned_rules(root: Path) -> str:
    """The text of the rules release that `root` cites."""
    from . import citations

    version = citations.pinned(root)
    try:
        return citations.rules_text(version, timeout=citations.STEP_FETCH_TIMEOUT)
    except (OSError, http.client.HTTPException) as error:
        raise RulesUnavailable(
            f"the {version.effective} rules could not be fetched: {error}"
        ) from error


def xmage_entry_problems(entry: object, rules: dict[str, str]) -> list[str]:
    """What is wrong with one entry of an XMage test ledger. `rules` is read only for a
    `disputed` entry."""
    from . import citations

    if not isinstance(entry, dict):
        return ["must be an object"]
    fields = cast(Json, entry)
    found: list[str] = []
    hash_ = fields.get("hash")
    if not isinstance(hash_, str) or not HASH.fullmatch(hash_):
        found.append("needs a 12-digit lowercase hex hash")
    states = fields.keys() - {"hash", "cr", "bug"}
    if len(states) != 1 or not states <= XMAGE_DISPOSITIONS:
        names = ", ".join(sorted(XMAGE_DISPOSITIONS))
        return [*found, f"needs exactly one of {names}"]
    state = next(iter(states))
    value = fields[state]
    if state == "scenario":
        titles = cast(list[object], value) if isinstance(value, list) else []
        if not titles or not all(isinstance(title, str) for title in titles):
            found.append("scenario must be a nonempty list of titles")
    elif state == "passes":
        if value is not True:
            found.append("passes must be true")
    elif not isinstance(value, str) or not value.strip():
        found.append(f"{state} needs a nonempty string")
    if state == "disputed":
        if not citations.has_rule(fields.get("cr"), rules):
            found.append("disputed needs a rule number from the pinned release in cr")
    elif "cr" in fields:
        found.append("cr belongs only beside disputed")
    if "bug" in fields and (
        fields["bug"] is not True or state not in ("scenario", "failing")
    ):
        found.append("bug must be true, and only beside scenario or failing")
    return found


def titled_in(titles: set[str], cards: Path) -> set[str]:
    """Those of `titles` that a card file under `cards` names. Only the files that hold one of
    them as text are read as Rust."""
    spellings = {t: (t, json.dumps(t, ensure_ascii=False)[1:-1]) for t in titles}
    found: set[str] = set()
    for path in cards.rglob("*.rs") if titles else ():
        text = path.read_text(encoding="utf-8")
        if any(a in text or b in text for a, b in spellings.values()):
            found |= scenarios([path]) & titles
    return found


def audit_xmage(root: Path, *, library_names: set[str]) -> list[str]:
    """Check the form of the XMage test ledgers and, on a machine with the XMage checkout
    at the pin, that no entry is missing or stale."""
    from . import citations, xmage_pin

    found: list[str] = []
    ledgers: dict[str, dict[str, object]] = {}
    for path in sorted((root / XMAGE_TESTS).glob("*.json")):
        name = f"{XMAGE_TESTS}/{path.name}"
        try:
            ledgers[name] = load(path, "test id")
        except ValueError as error:
            found.append(f"{name}: {error}")
    entries = [
        (f"{name} {key}", entry)
        for name, ledger in ledgers.items()
        for key, entry in ledger.items()
    ]
    disputed = any(isinstance(e, dict) and "disputed" in e for _, e in entries)
    rules = citations.parse_rules(pinned_rules(root)) if disputed else {}
    wanted: list[tuple[str, str]] = []
    for where, entry in entries:
        errors = xmage_entry_problems(entry, rules)
        found.extend(f"{where}: {error}" for error in errors)
        if not errors and isinstance(entry, dict):
            titles = cast(list[str], cast(Json, entry).get("scenario", []))
            wanted.extend((where, t) for t in titles if t not in library_names)
    in_cards = titled_in({title for _, title in wanted}, root / "engine" / "cards")
    found.extend(
        f"{where}: names a missing scenario {title!r}"
        for where, title in wanted
        if title not in in_cards
    )
    return found + xmage_pin.pin_problems(ledgers)


def audit_sources(
    root: Path,
    *,
    library_names: set[str] | None = None,
    shared_coverage: set[str] | None = None,
) -> list[str]:
    from . import citations

    questions = load(root / JUDGE_QUESTIONS, "URL")
    examples = load(root / RULES_EXAMPLES, "rule number")
    if not questions and not examples:
        return []
    text = pinned_rules(root)
    rules = citations.parse_rules(text)
    if not rules:
        raise ValueError("no rules found in the pinned release")
    example_hashes: dict[str, set[str]] = {}
    for rule, paragraph in citations.examples_in(text):
        example_hashes.setdefault(rule, set()).add(digest(paragraph))

    library = (
        scenarios((root / LIBRARY_DIR).rglob("*.rs"))
        if library_names is None
        else library_names
    )
    if shared_coverage is None:
        shared_coverage = library | {entry.name for entry in vocabulary.entries()}
    groups = set_groups.SetGroups()
    cards = root / "engine" / "cards"
    found: list[str] = []
    with card_store.Store(root / "data" / "card-store.tsv") as store:
        for file, ledger in ((JUDGE_QUESTIONS, questions), (RULES_EXAMPLES, examples)):
            judge = file == JUDGE_QUESTIONS
            for key, raw in ledger.items():
                where = f"{file} {key}"
                if judge and not question_url(key):
                    found.append(
                        f"{where}: expected a URL on an approved judge question host"
                    )
                    continue
                if not judge and not citations.has_rule(key, rules):
                    found.append(f"{where}: unknown rule in the pinned release")
                    continue
                try:
                    entries = by_hash(raw, {"cr"} if judge else set())
                except ValueError as error:
                    found.append(f"{where}: {error}")
                    continue
                for hash_, entry in entries.items():
                    location = f"{where} {hash_}"
                    errors: list[str] = []
                    if judge and ("unconfirmed" not in entry or "cr" in entry):
                        if not citations.has_rule(entry.get("cr"), rules):
                            errors.append(
                                "needs a rule number from the pinned release in cr"
                            )
                    if not judge and hash_ not in example_hashes.get(key, set()):
                        errors.append("hash matches no example under this rule")
                    names = entry.get("cards")
                    available = set(library)
                    if not isinstance(names, list):
                        errors.append("needs a cards list")
                    else:
                        for name in cast(list[object], names):
                            record = full_card(store, name)
                            if record is None:
                                errors.append(
                                    f"cards contains {name!r}, which is not a full card name from the card store"
                                )
                            elif "scenario" in entry:
                                card = groups.card_path(record, cards)
                                if card.is_file():
                                    available |= scenarios([card])
                    errors.extend(
                        evidence_problems(entry, available, shared_coverage, store)
                    )
                    found.extend(f"{location}: {error}" for error in errors)
    return found


def audit_tree(root: Path, bulk: Path) -> list[str]:
    ledger = root / "data" / LEDGER.name
    pinned = root / "data" / SKIPPED_FOR_TWO_PLAYERS.name
    skipped = frozenset(
        (name, str(digest))
        for name, digests in (load(pinned) if pinned.is_file() else {}).items()
        for digest in cast(list[object], digests)
    )
    library = root / LIBRARY_DIR
    library_names = scenarios(library.rglob("*.rs"))
    shared_coverage = library_names | {entry.name for entry in vocabulary.entries()}
    return (
        two_player_problems(load(ledger), skipped)
        + audit(
            ledger,
            bulk,
            store_path=root / "data" / card_store.STORE.name,
            cards=root / "engine" / "cards",
            library=library,
            groups_path=root / "data" / GROUPS.name,
            library_names=library_names,
            shared_coverage=shared_coverage,
        )
        + audit_sources(
            root, library_names=library_names, shared_coverage=shared_coverage
        )
        + audit_xmage(root, library_names=library_names)
    )


def step() -> int:
    bulk = scryfall.cache_dir() / "rulings.jsonl.gz"
    if not bulk.is_file():
        print(f"rulings: skipped: {bulk} is not cached")
        return 0
    try:
        found = audit_tree(paths.REPO, bulk)
    except (ValueError, OSError) as error:
        found = [str(error)]
    for error in found:
        print(f"rulings: {error}")
    return 1 if found else 0
