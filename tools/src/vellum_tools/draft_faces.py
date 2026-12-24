"""Draft a card of several faces (`draft.FACE_LAYOUTS`) from Phase's entry for each face.

Phase parses each face of a transforming, adventure, split or modal double-faced card as its
own entry, keyed by the face's own name ("delver of secrets" and "insectile aberration",
"fire" and "ice"), with the card's layout. Each face is translated as a card of one face is
(`draft.compose_face`), and the card is
`card_with_shape(Card::X, PrintedShape::X, &[Printed::Front.abilities(..), ..])`, one
`Printed` face for each of the store's faces in its order. The printed shape, and the rules
of the layout (transforming, casting an adventure, choosing a split half or a face), come
from the card store, so the draft says only each face's abilities.
"""

from __future__ import annotations

import re
from collections.abc import Callable
from dataclasses import replace
from typing import cast

from . import card_store, render_diff, set_groups
from .draft import Audit, Candidate, Clause, Draft, FaceDraft, compose_face
from .phase_draft.hoist import TRIGGER_CONST, referenced

Json = card_store.Json

# A card-local static's name, as a reader writes it: `static NAME: Type = ..;`.
STATIC: re.Pattern[str] = re.compile(r"static\s+(\w+)\s*:")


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
    blocked = unsupported_shape(record)
    if blocked:
        return Draft("", tuple(blocked), source_note)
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
    parts = distinct_triggers(parts)
    statics, clash = merged_statics(parts)
    if clash:
        reason = "Two faces define different card-local statics of this name"
        return Draft("", (Clause(clash, reason, f"layout:{layout}.static"),))
    faces = "".join(f"\n        {part.expression}," for part in parts)
    front = render_diff.oracle_faces(record)[0].name
    creating = list(dict.fromkeys(t for part in parts for t in part.build.creating))
    expression = (
        "card_with_shape(\n"
        f"    Card::{set_groups.camel(set_groups.file_name(record))},\n"
        f"    PrintedShape::{set_groups.camel(front)},\n"
        f"    &[{faces}\n    ],\n)"
    )
    if creating:
        expression += f".creating(&[{', '.join(creating)}])"
    uses = sorted({use for part in parts for use in part.build.uses})
    return Draft(
        expression,
        (),
        next((part.note for part in parts if part.note), source_note),
        "".join(
            f"{line}\n" for line in [*uses, *referenced(statics, expression)]
        ),
        front_audits(parts),
    )


def unsupported_shape(record: Json) -> list[Clause]:
    """A card whose layout needs an intrinsic ability or a combined face that this draft
    does not write. A Siege needs `Ability::siege()` first among its front face's abilities
    and a fused split card needs `Face::fused(..)` with a combined spell; without them the
    definition check panics in const evaluation, so each blocks the card with its reason.
    """
    faces = cast(list[Json], record.get("faces", []))
    text = " ".join(str(face.get("oracle_text", "")) for face in faces)
    types = " ".join(str(face.get("type_line", "")) for face in faces)
    if "Siege" in types.split():
        return [
            Clause(
                str(record.get("name")),
                "A Siege needs Ability::siege()",
                "layout:Siege",
            )
        ]
    if re.search(r"^Fuse\b", text, re.MULTILINE):
        return [
            Clause(
                str(record.get("name")), "A fuse card needs a fused face", "layout:fuse"
            )
        ]
    return []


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
