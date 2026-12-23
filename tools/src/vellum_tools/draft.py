"""Draft a card from Phase, filling gaps with exactly matching rendered abilities."""

from __future__ import annotations

import difflib
import re
from collections.abc import Callable
from dataclasses import dataclass, field
from functools import cache, cached_property
from pathlib import Path
from typing import cast

from . import (
    card,
    card_files,
    card_store,
    phase_data,
    phase_draft,
    render_diff,
    set_groups,
    store_cards,
)
from .draft_reading import Candidate as Candidate
from .phase_draft import shapes
from .phase_draft.build import token_face
from .draft_reading import Clause as Clause
from .draft_reading import Reading as Reading

Json = card_store.Json
Ability = phase_draft.Ability
Build = phase_draft.Build
Unsupported = phase_draft.Unsupported

SPELL = "Ability::spell()"
# A modal spell's whole spell ability, which a reader of Phase's `modal` drafts at once.
MODAL = "Ability::modal("
# The layouts whose faces are each drafted from Phase's entry for that face (`draft_faces`).
# The store gives the card's printed shape and the layout's rules: transforming, casting an
# adventure, choosing a split half or a modal face. Every other multi-face layout, such as a
# saga or a flip card, has rules that need more than each face's abilities.
FACE_LAYOUTS: frozenset[str] = frozenset(
    {"transform", "adventure", "split", "modal_dfc"}
)
# The layouts `just card ingest` drafts.
DRAFTED_LAYOUTS: frozenset[str] = FACE_LAYOUTS | {"normal"}
KEYWORDS = {
    "FirstStrike": "first strike",
    "DoubleStrike": "double strike",
}

# Oracle paragraph breaks also delimit abilities on permanents. On spells Phase
# may return a builder for each sentence, even within a single paragraph.
SENTENCE: re.Pattern[str] = re.compile(r"(?<=[.!?])\s+|\n+")


def clauses(text: str, context: render_diff.Context) -> tuple[str, ...]:
    normalized = render_diff.normalize(text, context)
    if context.spell:
        return tuple(part for part in SENTENCE.split(normalized) if part)
    return tuple(normalized.splitlines())


@dataclass(frozen=True)
class Audit:
    """An ability of a draft whose clause an audited card file also says: the `agree` step of
    `just card ingest` checks that the two have the same value."""

    # The index of the ability in the draft's `.abilities(&[..])` list.
    ability: int
    # The audited card whose only ability says the same clause.
    card: str
    # The clause, as `clauses` normalises it.
    text: str


@dataclass(frozen=True)
class Draft:
    """The expression for the card file and any Oracle text still needing work."""

    expression: str
    unresolved: tuple[Clause, ...] = ()
    source_note: str = ""
    # `use` lines and card-local statics that go above `pub static CARD`.
    preamble: str = ""
    # The abilities taken from Phase whose clauses an audited card also says.
    audits: tuple[Audit, ...] = ()

    @property
    def complete(self) -> bool:
        return bool(self.expression) and not self.unresolved


@dataclass(frozen=True)
class PhaseCandidates:
    abilities: tuple[Candidate, ...] = ()
    keywords: frozenset[str] = frozenset()
    rejected: tuple[Clause, ...] = ()
    note: str = ""
    build: Build = field(default_factory=Build)
    keyword_clauses: frozenset[str] = frozenset()


def phase_candidates(
    entry: Json | None,
    oracle: render_diff.Face,
    context: render_diff.Context,
    land_types: set[str],
    made_tokens: Callable[[], list[Json]] | None = None,
    card_name: str = "",
    crate_token_faces: Callable[[str], frozenset[str]] | None = None,
) -> PhaseCandidates:
    if entry is None:
        return PhaseCandidates(note="Phase has no parse for this card.")
    source_text = entry.get("oracle_text") or ""
    if not isinstance(source_text, str) or render_diff.normalize(
        source_text, context
    ) != render_diff.normalize(oracle.text, context):
        return PhaseCandidates(note="The Phase and card store Oracle texts differ.")
    lines = render_diff.strip_reminder_text(oracle.text, context).splitlines()
    entry = shapes.card(entry, lines, context)
    cost = entry.get("mana_cost")
    shards = cost.get("shards", []) if isinstance(cost, dict) else []
    build = Build(
        oracle_lines=lines,
        has_x="X" in shards,
        card_type=entry.get("card_type"),
        is_spell=context.spell,
        additional_cost=entry.get("additional_cost"),
        card_name=card_name,
    )
    if made_tokens is not None:
        build.made_tokens = made_tokens
    if crate_token_faces is not None:
        build.crate_token_faces = crate_token_faces
    reading = Reading(build)
    try:
        phase_draft.costs.check_printed_cost(cost)
    except Unsupported as error:
        reading.rejected.append(Clause("", str(error), error.node_kind))
    known = store_cards.keywords()
    keywords: set[str] = set()
    for keyword in phase_draft.items(entry.get("keywords", [])):
        if isinstance(keyword, str) and keyword in phase_draft.registry.KEYWORDS:
            reading.keyword(keyword, keyword)
        elif isinstance(keyword, str):
            text = KEYWORDS.get(keyword, keyword.lower())
            if text in known:
                keywords.add(text)
            elif keyword.lower() in known:
                keywords.add(keyword.lower())
        elif (
            name := phase_draft.keywords.name(keyword)
        ) in phase_draft.registry.KEYWORDS:
            reading.keyword(str(name), keyword)
    abilities = phase_draft.items(entry.get("abilities", []))
    modes = modal_modes(entry.get("modal"), abilities)
    for field_name in phase_draft.card.FIELDS:
        value = entry.get(field_name)
        if value:
            if field_name == "modal" and modes:
                value = {**cast(Json, value), "modes": [abilities[i] for i in modes]}
            reading.card_field(field_name, value)
    intrinsic = {
        f"Ability::tap_for_mana(ManaSet::one(ManaColor::{color}))"
        for subtype, color in phase_draft.BASIC_LAND_COLORS.items()
        if subtype in land_types
    }
    triggers = phase_draft.items(entry.get("triggers", []))
    consumed = reading.trigger_lists(triggers)
    for field_name, convert in (
        ("abilities", lambda raw: [phase_draft.ability(raw, build)]),
        ("triggers", lambda raw: phase_draft.triggers.abilities(raw, build)),
        ("replacements", lambda raw: [phase_draft.replacement(raw, build)]),
        ("static_abilities", lambda raw: [phase_draft.statics.static(raw, build)]),
    ):
        for index, raw in enumerate(phase_draft.items(entry.get(field_name, []))):
            if field_name == "triggers" and index in consumed:
                continue
            # The modes of a modal spell are read with its `modal` field.
            if field_name == "abilities" and index in modes:
                continue
            if reading.dropped(field_name, raw):
                continue
            nodes = reading.split(field_name, raw)
            if nodes is not None:
                if not nodes:
                    continue
                reading.attempt(
                    str(cast(Json, raw).get("description") or ""),
                    lambda nodes=nodes, convert=convert: [
                        drafted for node in nodes for drafted in convert(node)
                    ],
                )
                continue
            node = phase_draft.Node(raw, field_name)
            description = node.take("description")
            try:
                if (
                    description is None
                    and field_name == "abilities"
                    and intrinsic
                    and phase_draft.ability(raw).builder in intrinsic
                ):
                    continue
            except Unsupported as error:
                reading.rejected.append(Clause("", str(error), error.node_kind))
                continue
            reading.attempt(
                str(description or ""),
                lambda: convert(raw),
                None if isinstance(description, str) and description else field_name,
            )
    reading.unmatched_drops()
    return PhaseCandidates(
        tuple(reading.abilities),
        frozenset(keywords),
        tuple(reading.rejected),
        build=build,
        keyword_clauses=frozenset(reading.keyword_clauses | set(build.face_lines)),
    )


def modal_modes(modal: object, abilities: list[object]) -> set[int]:
    """The indexes in `abilities` of a modal spell's modes: Phase writes each mode as a
    `Spell` ability with no description, as many as the `modal` object's `mode_count`.
    None where they cannot be told apart from the face's other abilities."""
    if not isinstance(modal, dict):
        return set()
    found = {
        index
        for index, raw in enumerate(abilities)
        if isinstance(raw, dict)
        and raw.get("kind") == "Spell"
        and not raw.get("description")
    }
    return found if len(found) == cast(Json, modal).get("mode_count") else set()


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


def definition(
    record: Json,
    abilities: list[Ability],
    keywords: list[str],
    build: Build | None = None,
) -> str:
    """The expression of a card of one face."""
    build = build if build is not None else Build()
    face = render_diff.oracle_faces(record)[0]
    return (
        face_expression(face.name, abilities, keywords, build)
        + ".card()"
        + creating(build)
    )


def creating(build: Build) -> str:
    """The `.creating(&[..])` that follows a card's expression, if it makes anything."""
    return f".creating(&[{', '.join(build.creating)}])" if build.creating else ""


def face_expression(
    name: str, abilities: list[Ability], keywords: list[str], build: Build
) -> str:
    """The `Printed::<Face>` expression of the face called `name`. The abilities `build`
    hoisted for `delay(n)` follow the face's own, and each other part of `build` is emitted
    only when it is not empty."""
    expression = f"Printed::{set_groups.camel(name)}"
    flags = [f"Keywords::{keyword}" for keyword in keywords]
    flags += [flag for flag in build.flags if flag not in flags]
    if flags:
        expression += f".keywords({flags[0]}"
        expression += "".join(f".union({flag})" for flag in flags[1:]) + ")"
    if build.cast_condition:
        expression += f".cast_only_if(&{build.cast_condition[1]})"
    if build.additional:
        expression += f".additional_cost(&[{', '.join(build.additional)}])"
    listed = phase_draft.delayed.placed(
        [ability.expression(index) for index, ability in enumerate(abilities)],
        build.delayed,
    )
    # Flanking is a keyword bit and a triggered ability, and the definition check refuses the
    # bit without the ability (`KEYWORD_ABILITIES` in `vellum_card_build`).
    if "Keywords::FLANKING" in flags:
        listed = [*listed, "Ability::flanking()"]
    if listed:
        lines = "\n".join(f"    {ability}," for ability in listed)
        expression += f".abilities(&[\n{lines}\n])"
    for method, parts in (
        ("casting", build.casting),
        ("excepts", build.excepts),
        ("grants", build.grants),
    ):
        if parts:
            expression += f".{method}(&[{', '.join(parts)}])"
    return expression


def preamble(build: Build) -> str:
    """The `use` lines and card-local statics a draft needs above `pub static CARD`."""
    return "".join(f"{line}\n" for line in [*sorted(build.uses), *build.statics])


def without_ability_word(sentence: str) -> str:
    """Phase can omit the ability word when describing a trigger or an effect."""
    prefix, dash, body = sentence.partition("—")
    return body if dash and all(word.isalpha() for word in prefix.split()) else sentence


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


def compose(
    record: Json,
    entry: Json | None,
    fallback: Callable[[], tuple[Candidate, ...]],
    source_note: str = "",
    audit: bool = True,
) -> Draft:
    """The draft of a card of one face from its Phase entry."""
    faces = render_diff.oracle_faces(record)
    if record.get("layout") != "normal" or len(faces) != 1:
        return Draft(
            "",
            (Clause(f"Layout {record.get('layout')}", "requires a manual definition"),),
        )
    part = compose_face(record, 0, entry, fallback, source_note, audit)
    code = part.expression + ".card()" + creating(part.build) if part.expression else ""
    return Draft(
        code,
        part.unresolved,
        part.note,
        preamble(part.build) if code else "",
        part.audits if code else (),
    )


@dataclass(frozen=True)
class FaceDraft:
    """One face of a draft: its `Printed::<Face>` expression, without the `.card()` or
    `card_with_shape` that makes it a card, and what the card around it needs."""

    # Empty when nothing of the face could be drafted.
    expression: str
    unresolved: tuple[Clause, ...]
    note: str
    # The uses, statics and tokens the face needs from the card's file.
    build: Build
    # The audited abilities, by their index in this face's `.abilities(&[..])` list.
    audits: tuple[Audit, ...]


def compose_face(
    record: Json,
    index: int,
    entry: Json | None,
    fallback: Callable[[], tuple[Candidate, ...]],
    source_note: str = "",
    audit: bool = True,
) -> FaceDraft:
    """The draft of the card's face at `index` from `entry`, Phase's entry for that face.
    Without `audit` it has no `audits`, and `fallback` is called only for a clause that Phase
    does not translate."""
    faces = render_diff.oracle_faces(record)
    oracle = faces[index]
    name = str(record["name"])
    context = render_diff.context_of(name, [f.name for f in faces], oracle.spell)
    face = cast(list[Json], record["faces"])[index]
    types, _, subtypes = str(face.get("type_line", "")).partition(" — ")
    land_types = set(subtypes.split()) if "Land" in types.split() else set()
    try:
        phase = phase_candidates(
            entry,
            oracle,
            context,
            land_types,
            lambda: made_tokens(record),
            name,
            lambda name: crate_token_faces(record, name),
        )
    except Unsupported as error:
        phase = PhaseCandidates(note=str(error))
    text = clauses(oracle.text, context)
    known = store_cards.keywords()
    keywords: list[str] = []
    covered: list[Ability] = []
    build = phase.build
    unresolved: list[Clause] = []
    index = 0
    restriction = (
        clauses(build.cast_condition[0], context) if build.cast_condition else ()
    )
    keyword_clauses = {
        part for line in phase.keyword_clauses for part in clauses(line, context)
    }
    keyword_abilities: list[Ability] = []
    # Each ability taken from Phase whose clauses an audited candidate also matches, with
    # that candidate's card and the clauses. A spell's clauses, which merge into one
    # ability, are kept in `spell_clauses` and compared whole below.
    audited: list[tuple[Ability, str, str]] = []
    spell_clauses: list[str] = []
    while index < len(text):
        if restriction and text[index : index + len(restriction)] == restriction:
            index += len(restriction)
            restriction = ()
            continue
        sentence = text[index]
        if sentence in keyword_clauses:
            index += 1
            continue
        if sentence in phase.keywords:
            keywords.append(known[sentence])
            index += 1
            continue
        match = match_clause(text[index:], phase.abilities, context, name)
        if match is not None:
            size, candidate = match
            same = (
                match_clause(text[index:], fallback(), context, name) if audit else None
            )
            if same is not None and same[0] == size:
                audited.append(
                    (
                        candidate.ability,
                        same[1].card_name,
                        " ".join(text[index : index + size]),
                    )
                )
        else:
            match = match_clause(text[index:], fallback(), context, name)
        if match is None:
            plain = without_ability_word(sentence)
            rejection = next(
                (
                    item
                    for item in phase.rejected
                    if sentence in clauses(item.text, context)
                    or plain in clauses(item.text, context)
                ),
                None,
            )
            unresolved.append(
                Clause(sentence, rejection.reason, rejection.node_kind)
                if rejection
                else Clause(sentence, "No matching translated or rendered ability")
            )
            index += 1
        else:
            size, candidate = match
            abilities = (candidate.ability, *candidate.following)
            covered.extend(abilities)
            if candidate.keyword:
                keyword_abilities.extend(abilities)
            else:
                spell_clauses.extend(text[index : index + size])
            index += size
    for rejection in phase.rejected:
        if not rejection.text:
            unresolved.append(
                Clause("Unmapped Phase data", rejection.reason, rejection.node_kind)
            )
    body = [ability for ability in covered if ability not in keyword_abilities]
    # A modal ability supplies the whole spell body.
    modal_spell = len(body) == 1 and body[0].builder.startswith(MODAL)
    if oracle.spell and not modal_spell:
        joined = spell_body(body, build)
        if joined is None:
            unresolved.append(
                Clause(
                    oracle.text, "Spell clauses require manual ability or target wiring"
                )
            )
            covered = []
        elif body:
            effects, targets = joined
            first = covered.index(body[0])
            spell = Ability(SPELL, effects, targets)
            # The merged ability is audited only when one audited card says every clause
            # of the spell.
            whole = (
                match_clause(tuple(spell_clauses), fallback(), context, name)
                if audit
                else None
            )
            if whole is not None and whole[0] == len(spell_clauses):
                audited.append((spell, whole[1].card_name, " ".join(spell_clauses)))
            covered = [
                *covered[:first],
                spell,
                *(
                    ability
                    for ability in covered[first + 1 :]
                    if ability in keyword_abilities
                ),
            ]
    try:
        code = (
            face_expression(oracle.name, covered, keywords, build)
            if covered
            or keywords
            or build.flags
            or build.cast_condition
            or build.casting
            or build.additional
            or not text
            else ""
        )
    except Unsupported as error:
        # An ability that names an index the assembled face lacks would panic in const
        # evaluation, so the face is blocked with the reason instead of emitted.
        code = ""
        unresolved.append(Clause(oracle.name, str(error), error.node_kind))
    return FaceDraft(
        code,
        tuple(unresolved),
        source_note or phase.note,
        build,
        audits(covered, audited) if code else (),
    )


def audits(
    covered: list[Ability], audited: list[tuple[Ability, str, str]]
) -> tuple[Audit, ...]:
    """Each audited ability that the draft writes, by its index in `covered`. An ability a
    spell's merge replaced, or that a rejected spell dropped, is no longer there."""
    found: list[Audit] = []
    for ability, card_name, text in audited:
        index = next((i for i, a in enumerate(covered) if a is ability), None)
        if index is not None:
            found.append(Audit(index, card_name, text))
    return tuple(found)


def spell_body(
    body: list[Ability], build: Build
) -> tuple[tuple[str, ...], tuple[str, ...]] | None:
    """The effects and targets of a spell's abilities joined into its one ability, or None
    when one is not a spell ability or names its target in a way that cannot be
    renumbered. Each ability's targets follow the earlier ones', so its references move
    by their count."""
    if any(ability.builder != SPELL for ability in body):
        return None
    effects: list[str] = []
    targets: list[str] = []
    for ability in body:
        for expression in ability.effects:
            moved = (
                phase_draft.compose.shift_targets(
                    expression, len(targets), build, absolute=True
                )
                if targets
                else expression
            )
            if moved is None:
                return None
            effects.append(moved)
        targets.extend(ability.targets)
    return tuple(effects), tuple(targets)


def match_clause(
    remaining: tuple[str, ...],
    candidates: tuple[Candidate, ...],
    context: render_diff.Context,
    name: str,
) -> tuple[int, Candidate] | None:
    for candidate in candidates:
        if candidate.card_name == name:
            continue
        source_context = (
            render_diff.context_of(
                candidate.card_name, [candidate.card_name], context.spell
            )
            if candidate.card_name
            else context
        )
        parts = clauses(candidate.text, source_context)
        if parts and remaining[: len(parts)] == parts:
            builder = candidate.ability.builder
            if (
                candidate.keyword
                or (builder == SPELL or builder.startswith(MODAL)) == context.spell
            ):
                return len(parts), candidate
    return None


class Drafter:
    """Share the pinned input and rendered fallback across a set of card drafts."""

    def __init__(
        self,
        sources: card.Sources,
        renderer: render_diff.Renderer | None = None,
        audit: bool = True,
    ) -> None:
        self.sources = sources
        # Whether each draft names its `audits`. They change nothing of the draft's text, and
        # finding them compares every clause with every card a draft could borrow from.
        self.audit = audit
        self.renderer: render_diff.Renderer = renderer or render_diff.rendered

    @cached_property
    def phase(self) -> dict[str, Json] | str:
        return phase_data.read()

    @cached_property
    def files(self) -> dict[str, Path]:
        """The audited card files: those without the line that marks a draft nobody has
        read, so a draft never borrows from, or is compared with, another unread draft.
        """
        # Imported here: `card_ingest` imports this module.
        from .card_ingest import marker

        return {
            name: path
            for name, path in card_files.implemented(
                self.sources.cards, self.sources.store
            ).items()
            if marker.digits(path) is None
        }

    @cached_property
    def fallback(self) -> tuple[Candidate, ...]:
        return rendered_candidates(self.files, self.sources.store, self.renderer)

    def draft(self, record: Json, *, phase_gap: bool = False) -> Draft:
        if record.get("layout") in FACE_LAYOUTS:
            # Imported here: `draft_faces` imports this module.
            from . import draft_faces

            phase = self.phase
            data = None if phase_gap or isinstance(phase, str) else phase
            if phase_gap:
                note = "Phase reports a parse gap."
            else:
                note = phase if isinstance(phase, str) else ""
            return draft_faces.compose(
                record, data, lambda: self.fallback, note, self.audit
            )
        if phase_gap:
            return compose(
                record,
                None,
                lambda: self.fallback,
                "Phase reports a parse gap.",
                self.audit,
            )
        phase = self.phase
        name = str(record["name"])
        if isinstance(phase, str):
            return compose(record, None, lambda: self.fallback, phase, self.audit)
        return compose(
            record,
            phase.get(name.lower()),
            lambda: self.fallback,
            audit=self.audit,
        )


def render_status(record: Json, result: render_diff.Rendered | str) -> str:
    """Show the status of each sentence in the definition currently on disk."""
    if isinstance(result, str):
        return f"Could not render the card file.\n{result}"
    if len(result) != 1:
        return "The renderer did not return a single card."
    name = str(record["name"])
    oracle = render_diff.oracle_faces(record)
    by_name = {face.name: face.text for face in result[0][1]}
    lines = ["Rendered card file"]
    for face in oracle:
        if face.name not in by_name:
            lines.append(f"- {face.name}: no rendered face")
            continue
        context = render_diff.context_of(name, [f.name for f in oracle], face.spell)
        expected = (
            SENTENCE.split(render_diff.normalize(face.text, context))
            if face.text
            else []
        )
        raw = by_name[face.name]
        actual = SENTENCE.split(render_diff.normalize(raw, context)) if raw else []
        for op, i, j, start, stop in difflib.SequenceMatcher(
            a=expected, b=actual, autojunk=False
        ).get_opcodes():
            if op == "equal":
                lines.extend(f"- Match · {sentence}" for sentence in expected[i:j])
                continue
            for offset in range(max(j - i, stop - start)):
                old = expected[i + offset] if i + offset < j else ""
                new = actual[start + offset] if start + offset < stop else ""
                shown, _ = render_diff.word_diff(old, new)
                lines.append(f"- Diff · {shown}")
    if len(lines) == 1:
        lines.append("- Match · no rules text")
    return "\n".join(lines)
