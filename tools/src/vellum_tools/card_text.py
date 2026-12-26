"""The card-text check: every card file's rendered rules text matches its Oracle text.

`card render` (render_diff.py) turns each card's definition back into English and compares it
with the card's Oracle text in the card store. A definition that leaves out a clause renders
without it, so this check is what catches a card that does less than it says: Thieving Skydiver
once rendered without "If that artifact is an Equipment, attach it to this creature", and its
scenarios, which never stole an Equipment, passed in Vellum, XMage and Forge alike.

A mismatch passes when both texts use the same words and only their phrasing differs
(card_words.py): a clause that a definition leaves out takes its words with it. Any other mismatch
fails the check unless `data/card-text-allowlist.json` has an entry for the card that pins the
words that differ (`missing`, `extra` and `order`, as the failure prints them).

The words don't say who does what to whom, which a card's scenarios show. So a card without that
evidence (`needs_exact_text`) must match its Oracle text exactly, or have an entry whose `diff`
pins the paragraphs that differ (the word diff `card render` prints). An entry with a `diff` is
good for any card, so one that an oracle confirms later keeps its entry.

Each entry has a `reason`:

- `wording`: the definition does what the card says, and the renderer has no template for
  Oracle's words ("create a Clue token" for "investigate"). The `note` says in a sentence why the
  two texts mean the same thing.
- `escalated`: the definition leaves out a clause because the engine lacks the mechanic. The
  card must have an entry in `data/card-escalations.json` with `"partial": true` naming it, so
  the gap is recorded and `just card brief` shows it.

An entry whose card now matches, or that pins something other than what differs, fails the check,
so the list always says exactly what is pinned.
"""

from __future__ import annotations

import hashlib
import json
import re
import sys
from collections.abc import Container, Iterable, Sequence
from pathlib import Path
from typing import cast

from . import (
    card_files,
    card_header,
    card_store,
    card_words,
    paths,
    provisional,
    render_diff,
    set_groups,
)

ALLOWLIST: Path = paths.REPO / "data" / "card-text-allowlist.json"
ESCALATIONS: Path = paths.REPO / "data" / "card-escalations.json"
REASONS = ("wording", "escalated")
# A note that excuses a difference by the number of players. Games have up to six, so two texts
# that agree only when there is one opponent are a bug in the card, not a matter of wording.
TWO_PLAYERS: re.Pattern[str] = re.compile(
    r"\b(two|2)[- ]players?\b|\b(only )?one opponent\b|\bonly opponent\b", re.IGNORECASE
)
# The package whose `vellum_scenario` binary renders the cards, and the check's inputs outside
# the Rust packages: its two lists and its own code.
PACKAGE = "vellum_cards"
INPUTS = (
    r"^data/card-(text-allowlist|escalations)\.json$"
    r"|^tools/src/vellum_tools/(card_text|card_words|render_amounts|render_diff|render_order|render_phrases|card_store|provisional)\.py$"
    r"|^tools/src/vellum_tools/card_ingest/marker\.py$"
)

Json = card_store.Json


def needs_exact_text(path: Path) -> bool:
    """Whether the card in this file must match its Oracle text exactly: a Phase draft that
    nobody has read, or a card of which neither XMage nor Forge confirmed anything. The
    other debts of a provisional card (`provisional.DEBTS`) are settled by scenarios, which show
    then what its words don't."""
    return exact_text(path.read_text(encoding="utf-8"))


def exact_text(source: str) -> bool:
    parts = provisional.split(source)
    return parts.digits is not None or provisional.NO_ORACLE in parts.words


def card_record(path: Path, source: str, store: card_store.Store) -> Json | None:
    """Resolve the generated heading by lookup, with the filename lookup for older files."""
    lines = source.split("\n", 2)
    if len(lines) > 1 and lines[0] == card_header.START:
        # The first face is an alias for the full name of a split or double-faced card.
        line = lines[1].removeprefix(card_header.DOC)
        name = line.split(" {", 1)[0]
        record = store.card(name)
        if (
            record is not None
            and set_groups.set_module(str(record["first_set"])) == path.parent.name
            and set_groups.card_module(set_groups.file_name(record)) == path.stem
        ):
            return record
    name = card_files.name_of(path, store)
    return store.card(name) if name is not None else None


def pins(diff: render_diff.Diff, exact: bool) -> Json:
    """The keys that allow `diff` in an entry: its words, or its paragraphs for a card that needs
    its exact text and for one whose words are the same."""
    words = card_words.difference(diff)
    if exact or words.same:
        return {"diff": diff.lines}
    return words.pins()


def suggested(name: str, allowed: Json) -> str:
    """The entry that allows a difference, as a line to copy into the allowlist."""
    entry = {"reason": "wording", "note": "<why both mean the same>", **allowed}
    return f"  entry: {json.dumps(name)}: {json.dumps(entry, ensure_ascii=False)}"


def problems(
    diffs: dict[str, render_diff.Diff],
    allowlist: Json,
    escalations: Json,
    exact: Container[str],
) -> list[str]:
    """What is wrong with the rendered texts `diffs` against the allowlist: a mismatch it doesn't
    pin, an entry for a card that matches or has no file, and an entry that is malformed. The
    cards named in `exact` need their exact text (`needs_exact_text`).
    """
    found: list[str] = []
    for name, diff in sorted(diffs.items()):
        entry = cast(Json | None, allowlist.get(name))
        if diff.matches:
            if entry is not None:
                found.append(f"{name} now matches its Oracle text: drop its entry")
            continue
        words = card_words.difference(diff)
        # `pairs` is empty only for a diff that no comparison made, which proves nothing.
        same = bool(diff.pairs) and words.same and name not in exact
        wanted = pins(diff, name in exact)
        if entry is None:
            if same:
                continue
            said = f"{name} differs from its Oracle text"
        else:
            held = {k: v for k, v in entry.items() if k not in ("reason", "note")}
            if held == {"diff": diff.lines} or (held == wanted and not same):
                continue
            if same:
                found.append(
                    f"{name} now has the words of its Oracle text: drop its entry"
                )
                continue
            said = f"{name} differs from its Oracle text other than its entry pins"
        if name in exact:
            said += " (a card no oracle or reader confirmed needs its exact text)"
        found.append(
            "\n".join(
                [f"{said}:", *(f"  {x}" for x in diff.lines), suggested(name, wanted)]
            )
        )
    for name, value in sorted(allowlist.items()):
        entry = cast(Json, value)
        if name not in diffs:
            found.append(f"{name} has an entry but no card file: drop its entry")
        reason = entry.get("reason")
        if reason not in REASONS:
            found.append(f"{name}: reason must be one of {', '.join(REASONS)}")
        if not str(entry.get("note", "")).strip():
            found.append(f"{name}: say in `note` why the texts differ")
        differs = card_words.difference(diffs[name]) if name in diffs else None
        if differs and card_words.EVERY_OPPONENT in differs.extra:
            found.append(
                f"{name}: the definition names every opponent where Oracle does not, and no "
                "entry can allow that: name the player that Oracle names"
            )
        if TWO_PLAYERS.search(str(entry.get("note", ""))):
            found.append(
                f"{name}: `note` relies on a game of two players, and games have up to six: "
                "make the card do what its Oracle text says with several opponents"
            )
        escalation = cast(Json | None, escalations.get(name))
        partial = escalation is not None and escalation.get("partial") is True
        if reason == "escalated" and not partial:
            found.append(
                f"{name} is escalated but data/card-escalations.json has no partial entry"
            )
    return found


def accepted(name: str, diff: render_diff.Diff, exact: bool) -> str | None:
    """Why the check allows this card's difference from its Oracle text, or None if it doesn't."""
    allowlist = load(ALLOWLIST)
    pinned: Json = {name: allowlist[name]} if name in allowlist else {}
    if problems({name: diff}, pinned, load(ESCALATIONS), {name} if exact else ()):
        return None
    if not pinned:
        return "words its Oracle text differently (`just card render` shows how)"
    return f"differs as {ALLOWLIST.name} pins ({cast(Json, pinned[name])['reason']})"


def exact_names(files: Iterable[tuple[str, Path]]) -> set[str]:
    """The names, of these cards and their files, that need their exact text."""
    return {name for name, path in files if needs_exact_text(path)}


def affected(packages: list[str] | None) -> bool:
    """Whether a change to `packages` (`rust_tests.affected_packages`: the packages it touched
    and their dependents; None for all of them) can change what the check renders. A change
    outside [`PACKAGE`] and its dependencies cannot, so the fast check skips it there: after a
    change to the command-line crate alone it took 13 s on Windows."""
    return packages is None or PACKAGE in packages


def load(path: Path) -> Json:
    return cast(Json, json.loads(path.read_text())) if path.exists() else {}


ALLOWLIST_DIGEST_VERSION = "card-text-allowlist-v1"


def allowlist_inputs(card_paths: Sequence[Path], repo: Path = paths.REPO) -> list[str]:
    """Sorted repository-relative paths of card files named in `data/card-text-allowlist.json`."""
    allowlist = load(ALLOWLIST)
    if not allowlist:
        return []
    wanted: set[tuple[str, str]] = set()
    with card_store.Store(card_store.STORE) as store:
        for name in allowlist:
            record = store.card(name)
            if not record:
                continue
            first_set = set_groups.set_module(str(record["first_set"]))
            wanted.add((first_set, set_groups.card_module(name)))
            if " // " in name:
                wanted.add(
                    (first_set, set_groups.card_module(name.split(" // ", 1)[0]))
                )
    return sorted(
        path.relative_to(repo).as_posix()
        for path in card_paths
        if (path.parent.name, path.stem) in wanted
    )


def allowlist_digest(matched: Sequence[str]) -> str:
    """Digest of `card-text:allowlist` over its matched card files."""
    payload = json.dumps([ALLOWLIST_DIGEST_VERSION, list(matched)]).encode()
    return hashlib.sha256(payload).hexdigest()


def step(*args: str) -> int:
    """Renders every card file and holds each mismatch to the allowlist, with the binary the
    tests step's build already holds (render_diff.test_build_binary). `args` is unused.
    """
    del args
    binary = render_diff.test_build_binary()
    if isinstance(binary, str):
        print(f"card-text: {binary}")
        return 1
    texts = render_diff.rendered([], binary)
    if isinstance(texts, str):
        print(f"card-text: {texts}")
        return 1
    diffs: dict[str, render_diff.Diff] = {}
    with card_store.Store(card_store.STORE) as store:
        for name, faces in texts:
            record = cast(Json, store.card(name))
            canonical = str(record["name"])
            diffs[canonical] = render_diff.compare(
                canonical, render_diff.oracle_faces(record), faces
            )
        exact = exact_names(
            (str(cast(Json, store.card(name))["name"]), path)
            for name, path in card_files.implemented().items()
        )
    found = problems(diffs, load(ALLOWLIST), load(ESCALATIONS), exact)
    for line in found:
        print(f"card-text: {line}")
    if found:
        print(
            "card-text: fix the definition (see the card-writing skill), or pin a wording "
            f"difference in {ALLOWLIST.relative_to(paths.REPO)}"
        )
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(step(*sys.argv[1:]))
