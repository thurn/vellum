"""The tokens a card makes, as `draft` reads them from the card store."""

from __future__ import annotations

from functools import cache
from typing import cast

from . import card_store, set_groups
from .phase_draft.build import token_face

Json = card_store.Json


def made_tokens(record: Json) -> list[Json]:
    """The store's records of the tokens that the card `record` makes."""
    with card_store.Store() as store:
        return store.made_by(record)


@cache
def crate_groups() -> set_groups.SetGroups:
    return set_groups.SetGroups()


@cache
def linked_token_faces() -> dict[tuple[str, str], frozenset[str]]:
    """For each crate and token name, the distinct faces (`phase_draft.build.token_face`)
    of that token's printings that the crate's cards link, from the whole store."""
    groups = crate_groups()
    tokens: dict[str, Json] = {}
    links: list[tuple[str, str, str]] = []
    with card_store.Store() as store:
        for kind, record in store:
            if kind == "token":
                tokens[str(record["scryfall_id"])] = record
                continue
            try:
                crate = groups.group_of(record)
            except LookupError:
                continue
            for part in cast(list[Json], record.get("tokens", [])):
                links.append((crate, str(part["name"]), str(part["scryfall_id"])))
    out: dict[tuple[str, str], set[str]] = {}
    for crate, name, scryfall_id in links:
        if scryfall_id in tokens:
            face = token_face(tokens[scryfall_id], name)
            out.setdefault((crate, name), set()).add(face)
    return {key: frozenset(value) for key, value in out.items()}


def crate_token_faces(record: Json, name: str) -> frozenset[str]:
    """The distinct faces of the token `name` that the cards of `record`'s crate link."""
    try:
        crate = crate_groups().group_of(record)
    except LookupError:
        return frozenset()
    return linked_token_faces().get((crate, name), frozenset())
