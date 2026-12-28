"""Draft a card from Phase, filling gaps with exactly matching rendered abilities."""

from __future__ import annotations

import difflib
import json
import re
from collections.abc import Callable, Sequence
from dataclasses import dataclass, field
from functools import cached_property
from pathlib import Path
from typing import cast

from . import (
    card,
    card_files,
    card_store,
    clause_text,
    draft_twins,
    phase_data,
    phase_draft,
    render_diff,
    set_groups,
    store_cards,
)
from .draft_borrow import SPELL as SPELL
from .draft_borrow import portable_ability as portable_ability
from .draft_borrow import rendered_candidates as rendered_candidates
from .draft_reading import Candidate as Candidate
from .phase_draft import shapes
from .phase_draft.bridge import (
    b13_duals,
    b13_keywords,
    b13_words,
    b13_zoneall,
    b14_leveled,
    b14_saga,
    b14_words,
    b15_instead,
    b14_forms,
    b15_match,
)
from .phase_draft.modal_words import missing_description
from .draft_reading import Clause as Clause
from .draft_reading import Reading as Reading
from .draft_tokens import crate_token_faces, made_tokens
from .draft_wording import SENTENCE
from .draft_wording import clauses as clauses
from .draft_wording import lines_saying as lines_saying
from .draft_wording import worded as worded
from .draft_wording import wordings, worded_apart

Json = card_store.Json
Ability = phase_draft.Ability
Build = phase_draft.Build
Unsupported = phase_draft.Unsupported

# A modal spell's whole spell ability, which a reader of Phase's `modal` drafts at once.
MODAL = "Ability::modal("
# The layouts whose faces are each drafted from Phase's entry for that face (`draft_faces`).
# The store gives the card's printed shape and the layout's rules: transforming, casting an
# adventure, choosing a split half or a modal face. Every other multi-face layout, such as a
# saga or a flip card, has rules that need more than each face's abilities.
FACE_LAYOUTS: frozenset[str] = frozenset(
    {"transform", "adventure", "split", "modal_dfc"}
)
# The layouts of one face that are drafted as a normal card is: the rules of a Saga, a
# leveler, a Class or a Case are all said by its abilities.
ONE_FACE_LAYOUTS: frozenset[str] = frozenset(
    {"normal", "saga", "leveler", "class", "case"}
)
# The layouts `just card ingest` drafts.
DRAFTED_LAYOUTS: frozenset[str] = FACE_LAYOUTS | ONE_FACE_LAYOUTS | b14_forms.LAYOUTS
KEYWORDS = {
    "FirstStrike": "first strike",
    "DoubleStrike": "double strike",
}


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
    # The keywords Phase lists that nothing reads, by Phase's names.
    unread_keywords: frozenset[str] = frozenset()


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
    entry = shapes.card(b14_forms.meld_shape(entry, card_name), lines, context)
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
    unread: set[str] = set()
    for keyword in phase_draft.items(entry.get("keywords", [])):
        if isinstance(keyword, str) and keyword in phase_draft.registry.KEYWORDS:
            reading.keyword(keyword, keyword)
        elif isinstance(keyword, str):
            text = KEYWORDS.get(keyword, keyword.lower())
            if text in known:
                keywords.add(text)
            elif keyword.lower() in known:
                keywords.add(keyword.lower())
            else:
                unread.add(keyword)
            reading.expansion(keyword, keyword)
        elif (
            name := phase_draft.keywords.name(keyword)
        ) in phase_draft.registry.KEYWORDS:
            reading.keyword(str(name), keyword)
        elif name is not None:
            unread.add(name)
    for finish in phase_draft.registry.KEYWORD_FINISHERS:
        for text, convert in finish(build):
            reading.attempt(text, convert, keyword=True)
    entry = b14_leveled.read(b14_saga.read(entry, reading), reading)
    abilities = phase_draft.items(entry.get("abilities", []))
    modes = modal_modes(entry.get("modal"), abilities)
    for field_name in phase_draft.card.FIELDS:
        value = entry.get(field_name)
        if value:
            if field_name == "modal" and modes:
                value = {**cast(Json, value), "modes": [abilities[i] for i in modes]}
            reading.card_field(field_name, value)
    intrinsic = b13_duals.builders(land_types)
    listed_intrinsic: list[Ability] = []
    triggers = phase_draft.items(entry.get("triggers", []))
    lists = phase_draft.registry
    consumed = {
        "triggers": reading.lists(lists.TRIGGER_LISTS, "trigger", triggers),
        "static_abilities": reading.lists(
            lists.STATIC_LISTS,
            "static",
            phase_draft.items(entry.get("static_abilities", [])),
        ),
    }
    statics = phase_draft.items(entry.get("static_abilities", []))
    twins = draft_twins.shared_sentences(reading, statics, consumed["static_abilities"])
    for field_name, convert in (
        ("abilities", lambda raw: [phase_draft.ability(raw, build)]),
        ("triggers", lambda raw: phase_draft.triggers.abilities(raw, build)),
        ("replacements", lambda raw: [phase_draft.replacement(raw, build)]),
        ("static_abilities", lambda raw: [phase_draft.statics.static(raw, build)]),
    ):
        for index, raw in enumerate(phase_draft.items(entry.get(field_name, []))):
            if index in consumed.get(field_name, ()):
                continue
            # The modes of a modal spell are read with its `modal` field.
            if field_name == "abilities" and index in modes:
                continue
            if field_name == "static_abilities" and index in twins:
                if twins[index]:
                    draft_twins.attempt(reading, [statics[i] for i in twins[index]])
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
            if isinstance(description, str):
                description = clause_text.description(raw, description, lines)
            try:
                if description is None and field_name == "abilities" and intrinsic:
                    drafted = phase_draft.ability(raw)
                    if drafted.builder in intrinsic:
                        listed_intrinsic.append(drafted)
                        continue
            except Unsupported as error:
                reading.rejected.append(Clause("", str(error), error.node_kind))
                continue
            reading.attempt(
                str(description or ""),
                lambda: convert(raw),
                missing_description(raw, description, field_name),
                another=clause_text.excludes_self(field_name, raw),
            )
    if listed_intrinsic:
        try:
            said, mana_abilities = b13_duals.line(land_types, listed_intrinsic)
        except Unsupported as error:
            reading.rejected.append(Clause("", str(error), error.node_kind))
        else:
            reading.attempt(said, lambda: mana_abilities)
    reading.unmatched_drops()
    return PhaseCandidates(
        tuple(reading.abilities),
        frozenset(keywords),
        tuple(reading.rejected),
        build=build,
        keyword_clauses=frozenset(reading.keyword_clauses | set(build.face_lines)),
        unread_keywords=frozenset(unread),
    )


def unread_keyword(sentence: str, unread: frozenset[str]) -> str | None:
    """The keyword of `unread` that the clause, such as "flying, cycling {2}", writes."""
    for name in sorted(unread):
        spelled = KEYWORDS.get(name, re.sub(r"(?<!^)(?=[A-Z])", " ", name).lower())
        if re.search(rf"(?:^|[,;] ){re.escape(spelled)}\b", sentence, re.IGNORECASE):
            return name
    return None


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
        face_expression(face.name, abilities, keywords, build, face.text)
        + ".card()"
        + creating(build)
    )


def creating(build: Build) -> str:
    """The `.creating(&[..])` that follows a card's expression, if it makes anything."""
    return f".creating(&[{', '.join(build.creating)}])" if build.creating else ""


def face_expression(
    name: str,
    abilities: list[Ability],
    keywords: list[str],
    build: Build,
    text: str = "",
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
        build.statics,
    )
    # Flanking is a keyword bit and a triggered ability, and the definition check refuses the
    # bit without the ability (`KEYWORD_ABILITIES` in `vellum_card_build`).
    listed = b13_zoneall.link_exile(listed)
    if "Keywords::FLANKING" in flags:
        listed = [*listed, "Ability::flanking()"]
    if listed:
        lines = "\n".join(f"    {ability}," for ability in listed)
        expression += f".abilities(&[\n{lines}\n])"
        expression += wordings(abilities, len(build.grants), text)
    if flavored := b15_instead.face_words(abilities):
        expression += f".flavor_words(&[{', '.join(flavored)}])"
    for method, parts in (
        ("casting", build.casting),
        ("excepts", build.excepts),
        ("grants", build.grants),
    ):
        if parts:
            expression += f".{method}(&[{', '.join(parts)}])"
    return expression


def preamble(build: Build, expression: str | None = None) -> str:
    """The `use` lines and card-local statics a draft needs above `pub static CARD`."""
    return phase_draft.hoist.preamble(build.uses, build.statics, expression)


def compose(
    record: Json,
    entry: Json | None,
    fallback: Callable[[], tuple[Candidate, ...]],
    source_note: str = "",
    audit: bool = True,
) -> Draft:
    """The draft of a card of one face from its Phase entry."""
    faces = render_diff.oracle_faces(record)
    layout = str(record.get("layout"))
    if layout not in DRAFTED_LAYOUTS - FACE_LAYOUTS or len(faces) != 1:
        return Draft(
            "",
            (Clause(f"Layout {record.get('layout')}", "requires a manual definition"),),
        )
    part = compose_face(record, 0, entry, fallback, source_note, audit)
    name = set_groups.camel(faces[0].name)
    above, code = (
        part.expression and b14_forms.card_of(layout, part.expression, name, part.build)
    ) or b13_keywords.card_of(part.expression, name, part.build)
    code = code and code + creating(part.build)
    above = preamble(part.build, f"{above}\n{code}") + above
    return Draft(
        code,
        part.unresolved,
        part.note,
        above if code else "",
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
    abilities: tuple[Ability, ...] = ()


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
    name: str = str(record["name"])
    context: render_diff.Context = render_diff.context_of(
        name, [f.name for f in faces], oracle.spell
    )
    # A legendary card's short name, "Riku" of "Riku of Many Paths", is its name too.
    wording = render_diff.context_of(
        name, [f.name for f in faces], oracle.spell, legendary=oracle.legendary
    )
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
    # Where in `unresolved` each clause with neither a candidate nor a rejection is, and
    # the candidates some clause used: together they say why the clause has no match.
    unexplained: list[int] = []
    used: list[Candidate] = []
    # Each ability taken from Phase whose clauses an audited candidate also matches, with
    # that candidate's card and the clauses. A spell's clauses, which merge into one
    # ability, are kept in `spell_clauses` and compared whole below.
    audited: list[tuple[Ability, str, str]] = []
    spell_clauses: list[str] = []
    words = b14_words.printed_words(b13_words.printed(oracle.text), name)
    said_alone = [candidate.text for candidate in phase.abilities]
    text = b14_words.split_lines(text, said_alone, context)
    text = b15_match.split_quoted(text, said_alone, context, clauses)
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
        said = text[index:]
        word = b13_words.split(sentence, words)
        bare = (word[1], *said[1:]) if word else ()

        def find(
            candidates: tuple[Candidate, ...],
            said: tuple[str, ...] = said,
            bare: tuple[str, ...] = bare,
        ) -> tuple[int, Candidate] | None:
            return match_clause(said, candidates, context, name) or (
                match_clause(bare, candidates, context, name) if bare else None
            )

        match = find(phase.abilities)
        from_phase = match is not None
        match = match or find(fallback())
        ability = None
        if match is not None:
            ability = match[1].ability
            if word:
                ability = b13_words.worded(ability, word[0])
        if match is not None and ability is not None and from_phase and audit:
            same = find(fallback())
            if same is not None and same[0] == match[0]:
                audited.append(
                    (
                        ability,
                        same[1].card_name,
                        " ".join(said[: match[0]]),
                    )
                )
        if match is None:
            plain = word[1] if word else sentence
            rejection = next(
                (
                    item
                    for item in phase.rejected
                    if any(
                        clause_text.same(said, part, name, another)
                        for part in clauses(item.text, context)
                        for said in (sentence, plain)
                        # A rejected node's "other" may be missing too.
                        for another in (False, True)
                    )
                ),
                None,
            )
            if rejection is None:
                unexplained.append(len(unresolved))
                unresolved.append(Clause(sentence, ""))
            else:
                unresolved.append(
                    Clause(sentence, rejection.reason, rejection.node_kind)
                )
            index += 1
        else:
            size, candidate = match
            used.append(candidate)
            assert ability is not None
            abilities = [ability, *candidate.following]
            if not candidate.keyword:
                lines = lines_saying(text[index : index + size], oracle.text, context)
                abilities = worded_apart(abilities, lines, wording)
                if audited and audited[-1][0] is ability:
                    audited[-1] = (abilities[0], *audited[-1][1:])
            covered.extend(abilities)
            # A keyword, or a rule about the spell itself, is no part of the spell body.
            if (
                candidate.keyword
                or clause_text.spell_static(ability.expression(0))
                or (oracle.spell and b15_match.beside_spell(ability.expression(0)))
            ):
                keyword_abilities.extend(abilities)
            else:
                spell_clauses.extend(text[index : index + size])
            index += size
    mode_lines = {
        part
        for line in oracle.text.splitlines()
        if line.startswith("•")
        for part in clauses(line, context)
    }
    unused = any(candidate not in used for candidate in phase.abilities)
    for at in unexplained:
        sentence = unresolved[at].text
        if word_reason := b14_words.unmatched_reason(sentence, words):
            reason = word_reason
        elif sentence in mode_lines:
            reason = "Mode line with no matching ability"
        elif keyword := unread_keyword(sentence, phase.unread_keywords):
            reason = f"keyword:{keyword}"
        elif unused:
            reason = "Translated ability text differs"
        else:
            reason = "No translated ability"
        unresolved[at] = Clause(sentence, reason)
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
            later = b15_instead.later_word(body)
            if isinstance(later, str):
                unresolved.append(Clause(oracle.text, later))
                later = None
            effects, targets = joined
            first = covered.index(body[0])
            spell = Ability(
                SPELL,
                effects,
                targets,
                flavor_word=body[0].flavor_word,
                later_word=later,
            )
            lines = lines_saying(spell_clauses, oracle.text, context)
            spell = worded(spell, lines, wording)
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
        covered = phase_draft.registry.finished_face(face, covered, build)
        code = (
            face_expression(oracle.name, covered, keywords, build, oracle.text)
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
        tuple(covered),
    )


def audits(
    covered: list[Ability], audited: list[tuple[Ability, str, str]]
) -> tuple[Audit, ...]:
    """Each audited ability still written, by its index in `covered`."""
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
                phase_draft.target_numbers.shift_targets(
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
    # A candidate with the card's exact words is preferred to one `clause_text` pairs.
    for exact in (True, False):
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
            said = remaining[: len(parts)]
            if not parts or len(said) != len(parts) or (exact and said != parts):
                continue
            if not all(
                clause_text.same(oracle, part, name, candidate.another)
                for oracle, part in zip(said, parts, strict=True)
            ):
                continue
            builder = candidate.ability.builder
            if (
                candidate.keyword
                or (builder == SPELL or builder.startswith(MODAL)) == context.spell
                or clause_text.spell_static(candidate.ability.expression(0))
                or (context.spell and b15_match.beside_spell(builder))
            ):
                return len(parts), candidate
    return None


def audited(files: dict[str, Path]) -> dict[str, Path]:
    """The card files among `files` without the word that marks a draft nobody has read."""
    # Imported here: `card_ingest` imports this module.
    from .card_ingest import marker

    return {name: path for name, path in files.items() if marker.digits(path) is None}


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
        """The audited card files: those without the word that marks a draft nobody has
        read, so a draft never borrows from, or is compared with, another unread draft.
        """
        return audited(card_files.implemented(self.sources.cards, self.sources.store))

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
