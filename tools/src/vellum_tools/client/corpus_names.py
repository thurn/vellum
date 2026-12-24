"""The names a `just client corpus` or `describe` command gives, checked before anything is built.

The recorder once took the whole catalog, which takes most of an hour, in place of a name that
matched nothing, so every name has to match a card, a fixture or a story here.
"""

from __future__ import annotations

import difflib
import json
import sys
from collections.abc import Iterator

from .. import card_files, card_store, paths, store_cards, system
from ..ignite.script import slug
from . import corpus
from . import paths as client_paths

# Options whose value can be the next word.
_VALUED: frozenset[str] = frozenset(("--seats", "--layouts", "--moment"))
# A command with one of these names nothing, or takes no prefixes.
_UNNAMED: frozenset[str] = frozenset(
    ("--help", "-h", "--sweep", "--snapshot", "--against")
)
_STORY = "story"
# The most prefixes a refusal lists.
_LISTED = 20


def _words(arguments: list[str]) -> Iterator[tuple[int, str]]:
    """The prefixes of a `corpus` or `describe` command, each with its place."""
    if arguments[:1] not in (["corpus"], ["describe"]) or _UNNAMED & set(arguments):
        return
    valued = False
    for at, word in enumerate(arguments[1:], 1):
        if word.startswith("-"):
            valued = word in _VALUED
        elif valued:
            valued = False
        else:
            yield at, word


def _fixtures() -> list[str]:
    text = (client_paths.DATA / "fixtures.json").read_text(encoding="utf-8")
    return [str(each["name"]) for each in json.loads(text)["fixtures"]]


def _listed() -> list[str]:
    return (client_paths.DATA / "corpus.txt").read_text(encoding="utf-8").splitlines()


def _from_store(wanted: str) -> bool:
    """Whether `wanted` is the slug of a card that is complete from the card store, which has no
    file."""
    with card_store.Store() as store:
        return any(
            store_cards.complete(record) is not None
            for name in store.names("card")
            if slug(name) == wanted and (record := store.card(name)) is not None
        )


def _resolve(
    word: str, cards: set[str], fixtures: list[str], listed: list[str]
) -> str | None:
    """`word` as the recorder and the corpus take it, or None when it names nothing. A card's
    slug gets a `/`, so that it does not also name the fixtures that start with it."""
    card, slash, _ = word.partition("/")
    if card == _STORY:
        return word
    if slash:
        # A card that is gone still has lines for an update to remove.
        known = card in cards or any(line.startswith(word) for line in listed)
        return word if known or _from_store(card) else None
    if word in cards and word not in fixtures:
        return f"{word}/"
    if any(name.startswith(word) for name in fixtures):
        return word
    if any(line.startswith(f"{word}/") for line in listed):
        return f"{word}/"
    return f"{word}/" if _from_store(word) else None


def _unknown(word: str, cards: set[str], fixtures: list[str]) -> str:
    card = slug(word.partition("/")[0])
    if card in cards:
        close = [f"{card}/"]
    else:
        found = difflib.get_close_matches(card, [*cards, *fixtures], n=1)
        close = [f"{name}/" if name in cards else name for name in found]
    hint = f"; did you mean `{close[0]}`?" if close else ""
    return f"{word!r} matches no card, fixture or story{hint}"


def checked(arguments: list[str]) -> list[str]:
    """`arguments` with each prefix in the form the recorder takes. Raises ValueError naming
    every prefix that matches nothing, or, for an update of everything in a cloud session, the
    prefixes to give in its place."""
    words = list(_words(arguments))
    if not words:
        if (
            arguments[:1] == ["corpus"]
            and "--update" in arguments
            and not _UNNAMED & set(arguments)
            and system.in_cloud()
        ):
            raise ValueError(_refusal())
        return arguments
    cards = {slug(name) for name in card_files.implemented()}
    fixtures = _fixtures()
    listed = _listed()
    out = list(arguments)
    problems: list[str] = []
    for at, word in words:
        found = _resolve(word, cards, fixtures, listed)
        if found is None:
            problems.append(_unknown(word, cards, fixtures))
        elif arguments[0] == "describe":
            out[at] = found.removesuffix("/")
        else:
            out[at] = found
    if problems:
        raise ValueError("\n".join(problems))
    return out


def _refusal() -> str:
    """Why a cloud session does not record the whole catalog, with the prefixes that the text of
    `corpus.txt` shows to be missing or stale."""
    listed = _listed()
    named = {corpus.recorded_card(line) for line in listed if "/" in line}
    unrecorded = paths.REPO / corpus.UNRECORDED
    skipped: list[str] = (
        json.loads(unrecorded.read_text(encoding="utf-8"))["cards"]
        if unrecorded.is_file()
        else []
    )
    audited = {
        slug(name): name
        for names in corpus.cards_by_crate().audited.values()
        for name in names
    }
    wanted = [
        f"{each}/"
        for each, name in audited.items()
        if each not in named and name not in skipped
    ]
    cards = {slug(name) for name in card_files.implemented()}
    fixtures = set(_fixtures())
    wanted += [f"{each}/" for each in named - cards - {_STORY} if not _from_store(each)]
    wanted += [line for line in listed if "/" not in line and line not in fixtures]
    wanted.sort()
    refusal = (
        "a cloud session does not record the whole catalog, which takes most of an hour. "
        "Name what to record"
    )
    if not wanted:
        return f"{refusal}: the cards, fixtures or stories that you changed."
    more = f" (and {len(wanted) - _LISTED} more)" if len(wanted) > _LISTED else ""
    return f"{refusal}: `{corpus.UPDATE} {' '.join(wanted[:_LISTED])}`{more}"


def left_out_only(arguments: list[str]) -> str | None:
    """Why an update records nothing: every card it names is one the corpus leaves out."""
    words = [word for _, word in _words(arguments)]
    if arguments[:1] != ["corpus"] or "--update" not in arguments or not words:
        return None
    left = corpus.left_out()
    if not all(corpus.recorded_card(w) in left and "/" in w for w in words):
        return None
    return (
        f"Recorded nothing: the corpus leaves out {', '.join(words)} (a Phase draft that nobody "
        "has read, or a provisional card that owes `ui`)."
    )


def prepared(arguments: list[str]) -> list[str] | int:
    """The `corpus` or `describe` command to run, or the exit code of one that stops before
    anything is built, after saying why."""
    try:
        found = checked(arguments)
    except ValueError as error:
        print(f"just client {arguments[0]}: {error}", file=sys.stderr)
        return 1
    if nothing := left_out_only(found):
        print(nothing)
        return 0
    if found[0] == "corpus" and "--update" in found and not _UNNAMED & set(found):
        if not card_selection(found):
            print("Recording the whole catalog, which takes most of an hour.")
    return found


def card_selection(arguments: list[str]) -> tuple[str, ...]:
    """The recorder's `--names` arguments for a command that `checked` passed: an update or
    listing of any prefixes, or a `describe` of two or more cards. Otherwise nothing: one card's
    `describe` builds less with `--prefix`."""
    words = [word for _, word in _words(arguments)]
    if arguments[:1] == ["describe"]:
        if len(words) < 2:
            return ()
        words = [w if "/" in w else f"{w}/" for w in words]
    return tuple(["--names", *words]) if words else ()
