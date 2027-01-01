"""The record of each mechanic's presentation (`data/client/mechanics/<name>.json`), and
`just client mechanics`, which prints the mechanics that still lack one.

A record says what a player sees, hears and does for one mechanic. Every mechanic in the card
data has a record or a line in `data/client/mechanics-missing.txt`, never both, so that list
can only follow the records. `data/client/AGENTS.md` describes the fields.
"""

from __future__ import annotations

import argparse
import json
import re
from collections.abc import Callable, Mapping, Set
from dataclasses import dataclass
from pathlib import Path
from typing import Any, cast

from .. import conventions
from .. import paths as repo_paths
from ..sprint import calendar
from .command import Command

RECORDS = "data/client/mechanics"
MISSING = "data/client/mechanics-missing.txt"
LEVELS: tuple[str, ...] = ("signature", "family", "quiet")
ACTS: tuple[str, ...] = ("card", "player", "pile", "none")
SEATS: tuple[str, ...] = ("you", "opponent")
ADAPTED: tuple[str, ...] = ("phone", "three players")
VERDICTS: tuple[str, ...] = (
    "match",
    "exception",
    "no-equivalent",
    "evidence-missing",
    "mismatch",
)

Fail = Callable[[str, str], None]


@dataclass(frozen=True)
class References:
    """The names a record may use, read from the files that define them."""

    sounds: Set[str]
    effects: Set[str]
    prompts: Set[str]
    recordings: Set[str]
    exceptions: Set[int]
    entries: Mapping[str, str]
    """The kind of each named entry of `data/ui-conventions.json`."""


def _json(path: Path) -> dict[str, object]:
    return cast(dict[str, object], json.loads(path.read_text(encoding="utf-8")))


def references(root: Path) -> References:
    client = root / "data" / "client"
    corpus = (client / "corpus.txt").read_text(encoding="utf-8").splitlines()
    fixtures = cast(list[dict[str, str]], _json(client / "fixtures.json")["fixtures"])
    ruled = cast(dict[str, Any], _json(root / "data/ui-conventions.json"))
    return References(
        exceptions=set(conventions.exceptions(ruled)),
        entries={entry["name"]: entry["kind"] for entry in ruled["entries"]},
        sounds=set(
            cast(dict[str, object], _json(root / "data/audio/manifest.json")["sounds"])
        ),
        effects={path.stem for path in (client / "effects").glob("*.json")},
        prompts=set(
            cast(dict[str, object], _json(client / "screens.json")["prompt_shapes"])
        ),
        recordings={*corpus, *(fixture["name"] for fixture in fixtures)},
    )


def file_name(name: str) -> str:
    return f"{name.replace(' ', '-')}.json"


def _text(value: object) -> bool:
    return isinstance(value, str) and bool(value.strip())


def _number(value: object) -> bool:
    return isinstance(value, int | float) and not isinstance(value, bool)


def _object(
    value: object, field: str, keys: tuple[str, ...], fail: Fail
) -> dict[str, object] | None:
    """`value` as an object with exactly `keys`, or None after saying why it is not."""
    if not isinstance(value, dict):
        fail(field, f"must be an object with {', '.join(keys)}")
        return None
    found = cast(dict[str, object], value)
    for key in keys:
        if key not in found:
            fail(f"{field}.{key}" if field else key, "is missing")
    for key in found.keys() - set(keys):
        fail(f"{field}.{key}" if field else key, "is not a field of the format")
    return found if found.keys() == set(keys) else None


def _strings(
    value: object, field: str, keys: tuple[str, ...], fail: Fail
) -> dict[str, object] | None:
    found = _object(value, field, keys, fail)
    if found is not None:
        for key in keys:
            if not _text(found[key]):
                fail(f"{field}.{key}", "must be a non-empty string")
    return found


def _list(value: object, field: str, fail: Fail) -> list[object]:
    if isinstance(value, list) and value:
        return cast(list[object], value)
    fail(field, "must be a list that is not empty")
    return []


def _events(value: object, known: References, fail: Fail) -> None:
    sounds = 0
    events = _list(value, "events", fail)
    for index, event in enumerate(events):
        field = f"events[{index}]"
        found = _object(event, field, ("on", "effect", "sound"), fail)
        if found is None:
            continue
        if not _text(found["on"]):
            fail(f"{field}.on", "must be a non-empty string")
        if found["effect"] not in known.effects:
            fail(f"{field}.effect", "must name a file of data/client/effects")
        if not isinstance(found["sound"], list):
            fail(f"{field}.sound", "must be a list")
            continue
        for number, sound in enumerate(cast(list[object], found["sound"])):
            sounds += 1
            at = f"{field}.sound[{number}]"
            note = _object(sound, at, ("base", "pitch", "gain", "at_ms"), fail)
            if note is None:
                continue
            if note["base"] not in known.sounds:
                fail(f"{at}.base", "must be a sound of data/audio/manifest.json")
            for key in ("pitch", "gain"):
                if not _number(note[key]):
                    fail(f"{at}.{key}", "must be a number")
            at_ms = note["at_ms"]
            if not isinstance(at_ms, int) or isinstance(at_ms, bool) or at_ms < 0:
                fail(f"{at}.at_ms", "must be a whole number of milliseconds, 0 or more")
    if events and not sounds:
        fail("events", "must play a sound in at least one event")


def _video(value: object) -> bool:
    return bool(re.fullmatch(r"[A-Za-z0-9_-]{11}", str(value)))


def _time(value: object) -> bool:
    return bool(re.fullmatch(r"(\d+:)?\d+:\d\d(\.\d+)?", str(value)))


def _arena(value: object, field: str, fail: Fail) -> None:
    moment = _strings(value, field, ("recording", "from", "to", "seat", "shows"), fail)
    if moment is None:
        return
    if not _video(moment["recording"]):
        fail(f"{field}.recording", "must be a video id of 11 characters")
    for key in ("from", "to"):
        if not _time(moment[key]):
            fail(f"{field}.{key}", "must be a time such as 43:00 or 1:02:03.5")
    if moment["seat"] not in SEATS:
        fail(f"{field}.seat", f"must be one of {', '.join(SEATS)}")


def _vellum(value: object, field: str, known: References, fail: Fail) -> None:
    moment = _strings(value, field, ("recording", "at", "seat"), fail)
    if moment is None:
        return
    if moment["recording"] not in known.recordings:
        fail(
            f"{field}.recording",
            "must be a line of data/client/corpus.txt or a fixture of fixtures.json",
        )
    if moment["seat"] not in SEATS:
        fail(f"{field}.seat", f"must be one of {', '.join(SEATS)}")


def _verdict(
    found: dict[str, object], field: str, known: References, fail: Fail
) -> None:
    """What each verdict needs. `found` has every field, of the right type."""
    verdict = found["verdict"]
    convention = found["convention"]
    kind = known.entries.get(convention) if isinstance(convention, str) else None
    if verdict == "mismatch":
        fail(
            f"{field}.verdict",
            "is mismatch, which never lands: fix Vellum until it matches Arena, or"
            " keep the last version that conforms",
        )
    elif verdict not in VERDICTS:
        fail(f"{field}.verdict", f"must be one of {', '.join(VERDICTS)}")
    if verdict == "match" and not found["arena"] and kind != "settled":
        fail(
            f"{field}.arena",
            "must show the Arena moment that was matched, or `convention` must name a"
            " settled entry that has it; with neither, the verdict is evidence-missing",
        )
    number = found["exception"]
    if verdict == "exception":
        if type(number) is not int or number not in known.exceptions:
            fail(
                f"{field}.exception",
                "must be the number of an exception in data/ui-conventions.json",
            )
    elif number is not None:
        fail(f"{field}.exception", "must be null unless the verdict is exception")
    if verdict == "no-equivalent" and kind not in ("no-equivalent", "not-seen"):
        fail(
            f"{field}.convention",
            "must name an entry of data/ui-conventions.json of the kind no-equivalent"
            " or not-seen, which says how Vellum does this",
        )
    if verdict == "evidence-missing":
        if found["unknown"] is None:
            fail(f"{field}.unknown", "must say what no recording shows")
        if not found["searched"]:
            fail(f"{field}.searched", "must list the searches that were made")


def _interaction(value: object, field: str, known: References, fail: Fail) -> None:
    keys = (
        "name",
        "verdict",
        "exception",
        "convention",
        "arena",
        "vellum",
        "unknown",
        "searched",
        "adapted",
    )
    found = _object(value, field, keys, fail)
    if found is None:
        return
    if not _text(found["name"]):
        fail(f"{field}.name", "must be a non-empty string")
    convention = found["convention"]
    if convention is not None and convention not in known.entries:
        fail(
            f"{field}.convention",
            "must be null or the name of an entry of data/ui-conventions.json",
        )
    if found["unknown"] is not None and not _text(found["unknown"]):
        fail(f"{field}.unknown", "must be null or a non-empty string")
    searched = found["searched"]
    if searched is not None and not (
        isinstance(searched, list) and all(map(_text, cast(list[object], searched)))
    ):
        fail(f"{field}.searched", "must be null or a list of non-empty strings")
    if isinstance(found["arena"], list):
        for index, moment in enumerate(cast(list[object], found["arena"])):
            _arena(moment, f"{field}.arena[{index}]", fail)
    else:
        fail(f"{field}.arena", "must be a list")
    for index, moment in enumerate(_list(found["vellum"], f"{field}.vellum", fail)):
        _vellum(moment, f"{field}.vellum[{index}]", known, fail)
    adapted = found["adapted"]
    if not isinstance(adapted, list) or any(
        each not in ADAPTED for each in cast(list[object], adapted)
    ):
        fail(f"{field}.adapted", f"must be a list holding only {', '.join(ADAPTED)}")
    _verdict(found, field, known, fail)


def _record(record: object, known: References, fail: Fail) -> None:
    keys = (
        "name",
        "covers",
        "level",
        "family",
        "icon",
        "act",
        "prompt",
        "events",
        "refused",
        "silent",
        "interactions",
        "shown",
    )
    found = _object(record, "", keys, fail)
    if found is None:
        return
    name = found["name"]
    if not isinstance(name, str) or not name.strip() or name != name.lower():
        fail("name", "must be a non-empty string in lower case")
    covers = _list(found["covers"], "covers", fail)
    if not all(map(_text, covers)):
        fail("covers", "must hold only non-empty strings")
    elif covers and name not in covers:
        fail("covers", "must include the record's own name")
    if found["level"] not in LEVELS:
        fail("level", f"must be one of {', '.join(LEVELS)}")
    family = found["family"]
    if family is not None and not _text(family):
        fail("family", "must be null or the name of a record")
    elif found["level"] == "signature" and family is not None:
        fail("family", "must be null for a signature mechanic")
    elif found["level"] == "family" and family is None:
        fail("family", "must name the record whose animation this one shares")
    if found["icon"] is not None:
        _strings(found["icon"], "icon", ("mark", "when"), fail)
    act = _strings(found["act"], "act", ("on", "click"), fail)
    if act is not None and act["on"] not in ACTS:
        fail("act.on", f"must be one of {', '.join(ACTS)}")
    if found["prompt"] is not None:
        prompt = _strings(found["prompt"], "prompt", ("shape", "default"), fail)
        if prompt is not None and prompt["shape"] not in known.prompts:
            fail("prompt.shape", "must be a prompt shape of data/client/screens.json")
    _events(found["events"], known, fail)
    if found["refused"] is not None:
        _strings(found["refused"], "refused", ("points_at",), fail)
    if isinstance(found["silent"], list):
        for index, silent in enumerate(cast(list[object], found["silent"])):
            _strings(silent, f"silent[{index}]", ("choice", "why"), fail)
    else:
        fail("silent", "must be a list")
    interactions = _list(found["interactions"], "interactions", fail)
    for index, interaction in enumerate(interactions):
        _interaction(interaction, f"interactions[{index}]", known, fail)
    for index, shown in enumerate(_list(found["shown"], "shown", fail)):
        field = f"shown[{index}]"
        clip = _strings(shown, field, ("recording", "from", "to"), fail)
        if clip is not None and clip["recording"] not in known.recordings:
            fail(
                f"{field}.recording",
                "must be a line of data/client/corpus.txt or a fixture of fixtures.json",
            )


def read(
    root: Path, known: References
) -> tuple[dict[str, dict[str, object]], list[str]]:
    """The records by file name, and what is wrong with them."""
    records: dict[str, dict[str, object]] = {}
    problems: list[str] = []
    for path in sorted((root / RECORDS).glob("*.json")):
        label = f"{RECORDS}/{path.name}"

        def fail(field: str, why: str, label: str = label) -> None:
            problems.append(f"{label}: {field or 'record'} {why}")

        try:
            record: object = json.loads(path.read_text(encoding="utf-8"))
        except ValueError as error:
            fail("", f"is not JSON: {error}")
            continue
        _record(record, known, fail)
        if isinstance(record, dict):
            found = cast(dict[str, object], record)
            records[path.name] = found
            name = found.get("name")
            if isinstance(name, str) and file_name(name) != path.name:
                fail("name", f"belongs in {file_name(name)}")
    return records, problems


def covered(records: dict[str, dict[str, object]]) -> dict[str, list[str]]:
    """The records, by file name, that answer for each mechanic."""
    by_name: dict[str, list[str]] = {}
    for file, record in records.items():
        covers = record.get("covers")
        if isinstance(covers, list):
            for name in cast(list[object], covers):
                if isinstance(name, str):
                    by_name.setdefault(name, []).append(file)
    return by_name


def missing_names(root: Path) -> list[str]:
    return (root / MISSING).read_text(encoding="utf-8").splitlines()


def problems(root: Path, mechanics: Set[str]) -> list[str]:
    """Everything wrong with the records and the list of missing ones, for the mechanics in
    the card data."""
    records, found = read(root, references(root))
    names = {record.get("name"): file for file, record in records.items()}
    by_name = covered(records)
    for file, record in records.items():
        family = record.get("family")
        if isinstance(family, str) and (family not in names or names[family] == file):
            found.append(f"{RECORDS}/{file}: family must name another record")
    for name, files in sorted(by_name.items()):
        for file in files:
            if name not in mechanics:
                found.append(
                    f"{RECORDS}/{file}: covers {name!r}, which no card has as a mechanic"
                )
        if len(files) > 1:
            found.append(
                f"{RECORDS}/{files[1]}: covers {name!r}, which {files[0]} covers too"
            )
    listed = missing_names(root)
    if listed != sorted(set(listed)):
        found.append(f"{MISSING}: must be sorted, with each name once")
    for name in sorted(set(listed) - mechanics):
        found.append(f"{MISSING}: lists {name!r}, which no card has as a mechanic")
    for name in sorted(set(listed) & by_name.keys()):
        found.append(
            f"{MISSING}: lists {name!r}, which {RECORDS}/{by_name[name][0]} covers;"
            " remove the line"
        )
    for name in sorted(mechanics - set(listed) - by_name.keys()):
        found.append(
            f"{RECORDS}/{file_name(name)}: covers nothing, as the file is not there;"
            f" write the record for {name!r} or list it in {MISSING}"
        )
    return found


def report(root: Path, days: tuple[calendar.Day, ...]) -> list[str]:
    """What `just client mechanics` prints."""
    records, _ = read(root, references(root))
    missing = missing_names(root)
    levels = [record.get("level") for record in records.values()]
    lines = ["By level:"]
    lines += [f"  {level}: {levels.count(level)} recorded" for level in LEVELS]
    lines.append(f"  no record, so no level yet: {len(missing)}")
    lines.append("By day, the mechanics without a record:")
    owned: dict[int, list[str]] = {}
    left: list[str] = []
    for name in missing:
        try:
            owned.setdefault(calendar.owner(name, days), []).append(name)
        except LookupError:
            left.append(name)
    for number, named in sorted(owned.items()):
        lines.append(f"  day {number} ({len(named)}): {', '.join(named)}")
    if left:
        lines.append(f"  no day names these ({len(left)}): {', '.join(left)}")
    return lines


def run_mechanics(_args: argparse.Namespace) -> int:
    print("\n".join(report(repo_paths.REPO, calendar.days())))
    return 0


COMMANDS: tuple[Command, ...] = (
    Command(
        "mechanics",
        "the mechanics without a presentation record, by level and by day",
        (
            ("just client mechanics", "every mechanic still to be recorded"),
            ("just client mechanics | head -n 5", "only the count at each level"),
        ),
        run_mechanics,
    ),
)
