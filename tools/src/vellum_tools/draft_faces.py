"""Draft a card of several faces (`draft.FACE_LAYOUTS`) from Phase's entry for each face.

Phase parses each face of a transforming, adventure, split or modal double-faced card as its
own entry, keyed by the face's own name ("delver of secrets" and "insectile aberration",
"fire" and "ice"), with the card's layout. Each face is translated as a card of one face is
(`draft.compose_face`), and the card is
`card_with_shape(Card::X, PrintedShape::X, &[Printed::Front.abilities(..), ..])`, one
`Printed` face for each of the store's faces in its order. The printed shape, and the rules
of the layout (transforming, casting an adventure, choosing a split half or a face), come
from the card store, so the draft says only each face's abilities. A Siege's intrinsic ability
and the fused face of a card with fuse are `phase_draft/bridge/b13_siege.py`'s.
"""

from __future__ import annotations

import re
from collections.abc import Callable
from dataclasses import replace
from typing import cast

from . import card_store, render_diff, set_groups
from .draft import Audit, Candidate, Clause, Draft, FaceDraft, compose_face
from .phase_draft.bridge import b13_siege
from .phase_draft.hoist import TRIGGER_CONST, preamble
from .phase_draft.node import Unsupported

Json = card_store.Json

# A card-local static's name, as a reader writes it: `static NAME: Type = ..;`.
STATIC: re.Pattern[str] = re.compile(r"static\s+(\w+)\s*:")

# The options that the back face lists as well as the front face, which prints them.
TURNED = ("CastingOption::Disturb(", "CastingOption::MoreThanMeetsTheEye(")


def compose(
    record: Json,
    phase: dict[str, Json] | None,
    fallback: Callable[[], tuple[Candidate, ...]],
    source_note: str = "",
    audit: bool = True,
) -> Draft:
    """The card's draft. Each face must have its own Phase entry with the card's layout: a
    face with none blocks the card as `layout:<layout>.face`. With `phase` None (no Phase
    data, or a parse gap) each face is drafted from `fallback` alone."""
    layout = str(record.get("layout"))
    parts: list[FaceDraft] = []
    unresolved: list[Clause] = []
    for index, face in enumerate(render_diff.oracle_faces(record)):
        entry = None if phase is None else phase.get(face.name.lower())
        if phase is not None and (entry is None or entry.get("layout") != layout):
            unresolved.append(
                Clause(
                    face.name,
                    f"Phase has no {layout} entry for this face",
                    f"layout:{layout}.face",
                )
            )
            continue
        part = compose_face(record, index, entry, fallback, source_note, audit)
        unresolved.extend(part.unresolved)
        parts.append(part)
    if unresolved or not all(part.expression for part in parts):
        note = next((part.note for part in parts if part.note), source_note)
        return Draft("", tuple(unresolved), note)
    parts = turned_back(distinct_triggers(parts))
    statics, clash = merged_statics(parts)
    if clash:
        reason = "Two faces define different card-local statics of this name"
        return Draft("", (Clause(clash, reason, f"layout:{layout}.static"),))
    names = [face.name for face in render_diff.oracle_faces(record)]
    card = f"Card::{set_groups.camel(set_groups.file_name(record))}"
    listed = [part.expression for part in parts]
    if "Fuse" in cast(list[str], record.get("keywords", [])):
        halves = [
            b13_siege.Half(name, part.expression, part.abilities, part.build)
            for name, part in zip(names, parts, strict=True)
        ]
        try:
            listed = b13_siege.fused(card, *halves)
        except Unsupported as error:
            clause = Clause(str(record.get("name")), str(error), error.node_kind)
            return Draft("", (clause,), source_note)
    faces = "".join(f"\n        {face}," for face in listed)
    creating = list(dict.fromkeys(t for part in parts for t in part.build.creating))
    if is_room(record):
        # `doors` adds the faces a Room has with both doors unlocked and with neither.
        rooms = "".join(f"\n        {part.expression}," for part in parts)
        expression = f"room(&doors(\n    {card},\n    &halves({rooms}\n    ),\n))"
    else:
        expression = (
            "card_with_shape(\n"
            f"    {card},\n"
            f"    PrintedShape::{set_groups.camel(names[0])},\n"
            f"    &[{faces}\n    ],\n)"
        )
    if creating:
        expression += f".creating(&[{', '.join(creating)}])"
    uses = {use for part in parts for use in part.build.uses}
    return Draft(
        expression,
        (),
        next((part.note for part in parts if part.note), source_note),
        preamble(uses, statics, expression),
        front_audits(parts),
    )


def distinct_triggers(parts: list[FaceDraft]) -> list[FaceDraft]:
    """`parts` with a later face's hoisted triggers renamed where an earlier face has a
    const of the same name: each face numbers its own, and the card's file holds them
    all."""
    taken: set[str] = set()
    renamed: list[FaceDraft] = []
    for part in parts:
        expression = part.expression
        statics = part.build.statics
        for name in [m[1] for s in statics if (m := TRIGGER_CONST.match(s))]:
            new = name
            while new in taken:
                new = f"TRIGGER_{int(new.removeprefix('TRIGGER_')) + 100}"
            if new != name:
                pattern = rf"\b{name}\b"
                expression = re.sub(pattern, new, expression)
                statics[:] = [re.sub(pattern, new, s) for s in statics]
            taken.add(new)
        renamed.append(replace(part, expression=expression))
    return renamed


def turned_back(parts: list[FaceDraft]) -> list[FaceDraft]:
    """`parts` with the front face's disturb or More Than Meets the Eye listed by the back face
    too, which is the face cast with it: the definition check refuses a card that lists it on its
    front alone.
    """
    turned = [o for o in parts[0].build.casting if o.startswith(TURNED)]
    if not turned or len(parts) != 2 or parts[1].build.casting:
        return parts
    casting = f".casting(&[{', '.join(turned)}])"
    return [parts[0], replace(parts[1], expression=parts[1].expression + casting)]


def is_room(record: Json) -> bool:
    """Whether the card is a Room, a split card whose halves share one type line (CR 709.5)."""
    faces = cast(list[Json], record.get("faces", []))
    types = str(faces[0].get("type_line", "")) if faces else ""
    return record.get("layout") == "split" and "Room" in types.split()


def merged_statics(parts: list[FaceDraft]) -> tuple[list[str], str]:
    """The card-local statics of every face, each once, and the name of one that two faces
    define differently ("" if none does), which the card's file could not hold twice."""
    merged: dict[str, str] = {}
    for line in (line for part in parts for line in part.build.statics):
        found = STATIC.search(line)
        key = found[1] if found else line
        if merged.setdefault(key, line) != line:
            return [], key
    return list(merged.values()), ""


def front_audits(parts: list[FaceDraft]) -> tuple[Audit, ...]:
    """The audits of the front face. The `agree` step compares the ability at an audit's
    index on a card's first face (`vellum_cards::agree::compare`), so a later face's audits
    are dropped: its abilities are still checked by every later step."""
    return parts[0].audits if parts else ()
