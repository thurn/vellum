"""Static abilities that Phase splits out of one sentence.

"Enchanted creature gets +2/+2 and is goaded." is two `static_abilities` entries that share
one `description`. Read one at a time, the first matches the Oracle clause and the second is
never asked for, so the draft would say only half of the sentence. They are read together
instead: every half is drafted, or the whole sentence is rejected.
"""

from __future__ import annotations

from typing import cast

from . import card_store, clause_text, phase_draft
from .draft_reading import Reading

Json = card_store.Json
Ability = phase_draft.Ability
SAME_PARAGRAPH = ".in_paragraph_before()"


def shared_sentences(
    reading: Reading, entries: list[object], consumed: set[int]
) -> dict[int, list[int]]:
    """For each entry that shares its `description` with another: the indexes of the whole
    group under its first index, and an empty list under every later one. A node that a
    keyword reader drops or rewrites is left to that reader."""
    if reading.build.splits:
        return {}
    groups: dict[str, list[int]] = {}
    for index, raw in enumerate(entries):
        if index in consumed or not isinstance(raw, dict):
            continue
        said = cast(Json, raw).get("description")
        if not isinstance(said, str) or not said:
            continue
        if reading.dropped("static_abilities", cast(Json, raw)):
            continue
        groups.setdefault(said, []).append(index)
    found: dict[int, list[int]] = {}
    for indexes in groups.values():
        if len(indexes) > 1:
            found.update({index: [] for index in indexes})
            found[indexes[0]] = indexes
    return found


def attempt(reading: Reading, entries: list[object]) -> None:
    """Adds one candidate that holds every half of the sentence `entries` share, the later
    ones in the paragraph of the first."""

    def convert() -> list[phase_draft.Ability]:
        drafted: list[phase_draft.Ability] = []
        for raw in entries:
            half = phase_draft.statics.static(raw, reading.build)
            if drafted and not half.builder.endswith(SAME_PARAGRAPH):
                half = Ability(half.expression() + SAME_PARAGRAPH)
            drafted.append(half)
        return drafted

    first = cast(Json, entries[0])
    reading.attempt(
        clause_text.description(first, str(first["description"])),
        convert,
        another=any(
            clause_text.excludes_self("static_abilities", raw) for raw in entries
        ),
    )
