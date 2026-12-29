"""The abilities a draft may borrow from hand-written cards, for a clause that Phase does not
translate: each is the only ability of a card whose rendered text matches its Oracle text.
"""

from __future__ import annotations

import re
from pathlib import Path

from . import card, card_store, render_diff
from .draft_reading import Ability, Candidate

SPELL = "Ability::spell()"

# A portable fallback comes from a prelude-only ability on a plain Printed face.
# A local constant, another card, or another face would need context from its
# source file. Keep those examples available to the writer without copying them.
PRINTED: re.Pattern[str] = re.compile(
    r"pub static CARD:\s*CardDef\s*=\s*Printed::\w+\s*\.abilities\(&\[(.*)\]\)\s*\.card\(\);",
    re.S,
)
TOKEN: re.Pattern[str] = re.compile(r'"(?:[^"\\]|\\.)*"|\w+(?:::\w+)*|[^\s]')
SPELL_ABILITY: re.Pattern[str] = re.compile(
    r"Ability::spell\(\)(?:\s*\.target\(&(.+)\))?\s*\.effect\(&(.+)\)", re.S
)
LOCAL: re.Pattern[str] = re.compile(r"\b(?:[A-Z]\w*|[a-z_]+)\b")


def portable_ability(source: str, spell: bool) -> Ability | None:
    prefix, marker, expression = source.partition("pub static CARD:")
    if prefix.strip() != "use crate::prelude::*;" or not marker:
        return None
    found = PRINTED.fullmatch((marker + expression).strip())
    if found is None:
        return None
    expression = found[1].strip().removesuffix(",").strip()
    depth = 0
    for token in TOKEN.findall(expression):
        if token in ("Card", "Printed", "Token", "Prop") or token.startswith(
            ("Card::", "Printed::", "Token::", "Prop::", "Self::", "crate::", "super::")
        ):
            return None
        if LOCAL.fullmatch(token) and (
            token[0].isupper() or token in ("self", "super", "crate")
        ):
            return None
        if token in ("(", "[", "{"):
            depth += 1
        elif token in (")", "]", "}"):
            depth -= 1
            if depth < 0:
                return None
        elif token == "," and depth == 0:
            return None
    if depth:
        return None
    if spell:
        matched = SPELL_ABILITY.fullmatch(expression)
        if matched is not None:
            target = (matched[1] or "").strip()
            return Ability(SPELL, (matched[2].strip(),), (target,) if target else ())
        return None
    return Ability(expression)


def rendered_candidates(
    files: dict[str, Path], store: Path, renderer: render_diff.Renderer
) -> tuple[Candidate, ...]:
    portable: dict[str, tuple[render_diff.Face, Ability]] = {}
    with card_store.Store(store) as opened:
        for name, record in zip(files, opened.cards(files), strict=True):
            faces = render_diff.oracle_faces(record)
            if len(faces) != 1:
                continue
            if ability := portable_ability(
                card.definition(files[name]), faces[0].spell
            ):
                portable[name] = (faces[0], ability)
    if not portable:
        return ()
    result = renderer(list(portable))
    if isinstance(result, str):
        return ()
    candidates: list[Candidate] = []
    for name, faces in result:
        if name in portable and len(faces) == 1:
            oracle, ability = portable[name]
            if render_diff.compare(name, [oracle], faces).matches:
                candidates.append(Candidate(faces[0].text, ability, name))
    return tuple(candidates)
