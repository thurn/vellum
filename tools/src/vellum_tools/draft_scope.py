"""Which unread Phase drafts a change can alter, for the `phase-drafts` and `borrowed-drafts`
checks of a landing.

A Phase draft is a card file `just card ingest` wrote and nobody has read (`card_ingest/marker.py`).
The checks compare what comes after its provisional line, so settling a debt on the line leaves
the draft as it was.
Its text depends on four things, and `affected` compares each between a base commit and the
working tree:

1. The draft's own file. The file is redrafted when it differs.
2. The card's row in the card store. The drafts of the changed rows are redrafted.
3. The hand-written cards it borrows from. The drafter fills a clause that Phase does not
   translate with the ability of a hand-written card whose whole rules text says that clause
   (`draft_borrow.rendered_candidates`), and takes the first such card in file order. So a card that is
   added, removed or edited can change exactly the drafts whose own text says all of its
   clauses, and those are redrafted. Comparing the texts needs no list of who borrowed from whom,
   and unlike such a list it also finds the draft that would borrow from a card added now.
4. Everything else the drafter reads (`SHARED`): the translator and the Phase pin. Every draft is
   redrafted when any of it differs.

A draft that none of these select has the same inputs as at the base, where it was checked, with
one exception. A borrowed card must render as its Oracle text, and how a card renders also depends
on the vocabulary and the renderer (`engine/crates/vellum_card/src/`,
`engine/crates/vellum_card_text/src/` and `engine/crates/vellum_cards/src/`). A change there selects no draft: nearly every engine landing
makes one, few drafts borrow, and to look compiled every card in the landing. The
`phase-drafts-daily` family redrafts every file once every 24 hours, so it finds a draft that such
a change alters.
"""

from __future__ import annotations

import json
import re
import subprocess
from collections.abc import Iterable, Mapping
from dataclasses import dataclass
from pathlib import Path
from typing import cast

from . import card, card_files, card_store, draft, render_diff, set_groups
from .card_ingest import marker

Json = card_store.Json
Clauses = tuple[str, ...]

STORE = "data/card-store.tsv"
CARDS = "engine/cards"
TOOLS = "tools/src/vellum_tools"
# What every draft depends on. A path ending in `/` stands for every file under it.
SHARED: tuple[str, ...] = (
    "data/catalogs.json",
    "data/phase-data.json",
    "data/set-groups.json",
    "rustfmt.toml",
    f"{TOOLS}/card_ingest/",
    f"{TOOLS}/phase_draft/",
    *(
        f"{TOOLS}/{name}.py"
        for name in (
            "card",
            "card_check",
            "card_files",
            "card_header",
            "card_new",
            "card_recall",
            "card_store",
            "catalogs",
            "clause_text",
            "draft",
            "draft_borrow",
            "draft_faces",
            "draft_reading",
            "draft_scope",
            "draft_tokens",
            "draft_wording",
            "phase_data",
            "provisional",
            "render_amounts",
            "render_diff",
            "render_order",
            "render_phrases",
            "set_groups",
            "store_cards",
        )
    ),
)


class GitFailed(Exception):
    """Git could not say what changed."""


@dataclass(frozen=True)
class Scope:
    # The drafts to make again, by card name, or None for all of them.
    names: frozenset[str] | None
    # Why, for the check's output.
    reason: str


def git(root: Path, *args: str, stdin: str | None = None) -> bytes:
    try:
        out = subprocess.run(
            ["git", "-C", str(root), *args],
            capture_output=True,
            input=None if stdin is None else stdin.encode(),
        )
    except OSError as error:
        raise GitFailed(str(error)) from error
    if out.returncode != 0:
        said = out.stderr.decode(errors="replace").strip()
        raise GitFailed(f"git {args[0]}: {said}")
    return out.stdout


def fork_point(root: Path, base: str) -> str | None:
    """The commit the tree's own changes start from: where it left `base`. None when the tree
    has no change of its own, because `HEAD` is `base` or an older commit of its branch and no
    file is edited. That is the tree of a tip verification, which checks every draft."""
    fork = git(root, "merge-base", base, "HEAD").decode().strip()
    head = git(root, "rev-parse", "HEAD").decode().strip()
    if fork == head and not git(root, "status", "--porcelain"):
        return None
    return fork


def changed_paths(root: Path, fork: str) -> dict[str, str | None]:
    """Every path that differs between `fork` and the working tree, new files included, with
    the id of the file's blob at `fork`, or None when it was not there."""
    tracked = git(
        root, "diff", "--raw", "--no-abbrev", "--no-renames", "-z", fork, "--"
    ).split(b"\0")
    found: dict[str, str | None] = {}
    # Records are `:<old mode> <new mode> <old id> <new id> <status>`, each then its path.
    for record, path in zip(tracked[::2], tracked[1::2]):
        _, _, old, _, status = record.decode().split()
        if status == "U":
            raise GitFailed(f"{path.decode()} is unmerged")
        found[path.decode()] = None if status == "A" else old
    for path in git(root, "ls-files", "--others", "--exclude-standard", "-z").split(
        b"\0"
    ):
        if path:
            found.setdefault(path.decode(), None)
    return dict(sorted(found.items()))


def blobs(
    root: Path, objects: Iterable[str], *, allow_missing: bool = False
) -> dict[str, str]:
    """Read blobs by object ID or revision and path, in one Git process.
    Missing objects raise an error unless `allow_missing` is set.
    """
    wanted = sorted(set(objects))
    if not wanted:
        return {}
    out = git(root, "cat-file", "--batch", stdin="".join(f"{i}\n" for i in wanted))
    found: dict[str, str] = {}
    at = 0
    # Each answer is `<id> blob <size>`, the content and a newline, or `<id> missing`.
    for blob in wanted:
        end = out.find(b"\n", at)
        head = out[at:end].split()
        if end >= 0 and allow_missing and out[at:end] == f"{blob} missing".encode():
            at = end + 1
            continue
        if end < 0 or len(head) != 3 or head[1] != b"blob":
            raise GitFailed(f"git cat-file: cannot read {blob}")
        start, size = end + 1, int(head[2])
        if len(out) <= start + size:
            raise GitFailed(f"git cat-file: {blob} is cut short")
        found[blob] = out[start : start + size].decode()
        at = start + size + 1
    return found


def text_now(root: Path, rel: str) -> str | None:
    path = root / rel
    return path.read_text(encoding="utf-8") if path.is_file() else None


@dataclass(frozen=True)
class StoreChange:
    # Every name a changed card row answers to.
    names: frozenset[str]
    # The changed card rows as they were and as they are, by name.
    records: Mapping[str, tuple[Json, ...]]
    # Whether a token's row or a card's list of tokens differs. A draft that makes a token
    # reads every printing of it that its crate's cards link (`draft.linked_token_faces`).
    tokens: bool


def store_change(old: bytes, new: bytes) -> StoreChange:
    names: set[str] = set()
    records: dict[str, list[Json]] = {}
    tokens = False
    before, after = set(old.splitlines()), set(new.splitlines())
    linked: tuple[dict[str, object], dict[str, object]] = ({}, {})
    for side, lines in enumerate((before - after, after - before)):
        for line in lines:
            raw, _, value = line.partition(b"\t")
            kind, _, name = raw.decode().partition(":")
            if kind == "token":
                tokens = True
            if kind != "card":
                continue
            record = cast(Json, json.loads(value))
            names |= {
                name,
                str(record.get("alias", name)),
                str(record.get("name", name)),
            }
            if "alias" not in record:
                records.setdefault(name, []).append(record)
                linked[side][name] = record.get("tokens", [])
    for name in {*linked[0], *linked[1]}:
        if linked[0].get(name, []) != linked[1].get(name, []):
            tokens = True
    return StoreChange(
        frozenset(names), {n: tuple(r) for n, r in records.items()}, tokens
    )


def lent(text: str | None, record: Json) -> draft.Ability | None:
    """The ability the drafter may borrow from the card file `text`: None for no file, an
    unread draft, or a definition that would not stand alone in another card's file."""
    if text is None or marker.split(text)[1] is not None:
        return None
    faces = render_diff.oracle_faces(record)
    if len(faces) != 1:
        return None
    return draft.portable_ability(card.code(text), faces[0].spell)


def said_by(record: Json) -> set[tuple[bool, Clauses]]:
    """The clauses a draft must say to borrow the ability of `record`'s card, with whether the
    card is a spell, since a spell borrows only from a spell. The drafter compares the
    card's rendered text, which must first match its Oracle text under a context that
    shortens a legendary name, so the clauses are read both ways."""
    face = render_diff.oracle_faces(record)[0]
    name = str(record["name"])
    contexts = (
        render_diff.context_of(name, [name], face.spell, legendary=legendary)
        for legendary in (False, True)
    )
    found = {(face.spell, draft.clauses(face.text, c)) for c in contexts}
    return {(spell, parts) for spell, parts in found if parts}


def says(record: Json, wanted: Iterable[tuple[bool, Clauses]]) -> bool:
    """Whether a face of `record`'s card has, in a row, all the clauses of one of `wanted`."""
    faces = render_diff.oracle_faces(record)
    for face in faces:
        context = render_diff.context_of(
            str(record["name"]), [f.name for f in faces], face.spell
        )
        text = draft.clauses(face.text, context)
        for spell, parts in wanted:
            if spell == face.spell and any(
                text[i : i + len(parts)] == parts
                for i in range(len(text) - len(parts) + 1)
            ):
                return True
    return False


def shared(path: str) -> bool:
    if any(path == s or (s.endswith("/") and path.startswith(s)) for s in SHARED):
        return True
    # A set crate's own manifest or build script can change how its cards render.
    return path.startswith(f"{CARDS}/") and card_files.FILE.match(path) is None


def affected(root: Path, base: str | None, found: Mapping[str, Path]) -> Scope:
    """The drafts among `found` (by card name) that the tree's changes since it left `base` can
    alter. All of them when there is no base, when the tree has no change of its own, or when
    git cannot say what changed."""
    if not base:
        return Scope(None, "IGNITE_BASE is not set")
    try:
        fork = fork_point(root, base)
        if fork is None:
            return Scope(None, "the tree is a commit of the base's own branch")
        return changed(root, fork, found)
    except GitFailed as error:
        return Scope(None, f"cannot tell what changed: {error}")


def changed(root: Path, fork: str, found: Mapping[str, Path]) -> Scope:
    paths = changed_paths(root, fork)
    for path in paths:
        if shared(path):
            return Scope(None, f"every draft reads {path}")
    rows = StoreChange(frozenset(), {}, False)
    if STORE in paths:
        rows = store_change(
            git(root, "show", f"{fork}:{STORE}"), (root / STORE).read_bytes()
        )
        if rows.tokens:
            return Scope(None, "a token's card store row changed")
    drafts = {path.relative_to(root).as_posix(): name for name, path in found.items()}
    names = {name for name in found if name in rows.names}
    names |= {drafts[path] for path in paths if path in drafts}
    wanted: set[tuple[bool, Clauses]] = set()
    with card_store.Store(root / STORE) as store:
        groups = set_groups.SetGroups()
        edited = {p: card_files.name_of(root / p, store) for p in paths if is_card(p)}
        lenders = {p: name for p, name in edited.items() if name is not None}
        for name, versions in rows.records.items():
            for record in versions:
                try:
                    path = groups.card_path(record, root / CARDS)
                except LookupError:
                    continue
                lenders[path.relative_to(root).as_posix()] = name
        ids = (paths.get(path) for path in lenders)
        before = blobs(root, (i for i in ids if i is not None))
        for path, name in lenders.items():
            now = store.card(name)
            versions = [*rows.records.get(name, ()), *([now] if now else [])]
            current = text_now(root, path)
            # A card whose row alone changed has the file it had at `fork`.
            blob = paths.get(path)
            was = current if path not in paths else before[blob] if blob else None
            texts = (was, current)
            for record in versions:
                old, new = (lent(text, record) for text in texts)
                if old == new and name not in rows.names:
                    # The edit left the ability as it was.
                    continue
                if old is not None or new is not None:
                    wanted |= said_by(record)
        if wanted:
            for name in found.keys() - names:
                record = store.card(name)
                if record is None or says(record, wanted):
                    names.add(name)
    return Scope(frozenset(names), "the others' inputs did not change")


def is_card(path: str) -> bool:
    return re.match(card_files.FILE, path) is not None
