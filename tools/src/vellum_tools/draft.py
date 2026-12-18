"""Draft a card from Phase, filling gaps with exactly matching rendered abilities."""

from __future__ import annotations

import difflib
import re
from collections.abc import Callable
from dataclasses import dataclass, field
from functools import cached_property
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

Json = card_store.Json
Ability = phase_draft.Ability
Build = phase_draft.Build
Unsupported = phase_draft.Unsupported

SPELL = "Ability::spell()"
# A modal spell's whole spell ability, which a reader of Phase's `modal` drafts at once.
MODAL = "Ability::modal("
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
class Clause:
    text: str
    reason: str
    node_kind: str = ""


@dataclass(frozen=True)
class Draft:
    """The expression for the card file and any Oracle text still needing work."""

    expression: str
    unresolved: tuple[Clause, ...] = ()
    source_note: str = ""
    # `use` lines and card-local statics that go above `pub static CARD`.
    preamble: str = ""

    @property
    def complete(self) -> bool:
        return bool(self.expression) and not self.unresolved


@dataclass(frozen=True)
class Candidate:
    text: str
    ability: Ability
    card_name: str = ""
    # Abilities placed right after this one: the rest of a keyword or trigger that is
    # several abilities.
    following: tuple[Ability, ...] = ()
    keyword: bool = False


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
) -> PhaseCandidates:
    if entry is None:
        return PhaseCandidates(note="Phase has no parse for this card.")
    source_text = entry.get("oracle_text") or ""
    if not isinstance(source_text, str) or render_diff.normalize(
        source_text, context
    ) != render_diff.normalize(oracle.text, context):
        return PhaseCandidates(note="The Phase and card store Oracle texts differ.")
    cost = entry.get("mana_cost")
    shards = cost.get("shards", []) if isinstance(cost, dict) else []
    build = Build(
        oracle_lines=render_diff.strip_reminder_text(oracle.text, context).splitlines(),
        has_x="X" in shards,
        is_spell=context.spell,
        additional_cost=entry.get("additional_cost"),
    )
    reading = Reading(build)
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


class Reading:
    """The candidates and rejections of one face, as `phase_candidates` reads it."""

    def __init__(self, build: Build) -> None:
        self.build = build
        self.abilities: list[Candidate] = []
        self.rejected: list[Clause] = []
        self.keyword_clauses: set[str] = set()
        # The keyword whose reader added each of `build.drops`, and whether a node
        # matched it.
        self.drop_names: list[str] = []
        self.drop_matched: list[bool] = []
        # Likewise for each of `build.splits`.
        self.split_names: list[str] = []
        self.split_matched: list[bool] = []

    def attempt(
        self,
        text: str,
        convert: Callable[[], list[Ability]],
        missing_description: str | None = None,
        *,
        keyword: bool = False,
    ) -> None:
        """Adds the abilities `convert` returns as one candidate, or its rejection,
        leaving nothing of a rejected ability in `build`."""
        build = self.build
        mark, uses = build.mark(), set(build.uses)
        try:
            if missing_description is not None:
                raise Unsupported(f"{missing_description}: missing description")
            drafted = convert()
            if not drafted:
                raise Unsupported("Phase node: no ability")
            following = tuple(drafted[1:]) + tuple(Ability(e) for e in build.following)
            build.following.clear()
            build.placed += 1 + len(following)
            # Phase gives the two rules of one sentence separate descriptions. Match
            # their joined text against Oracle before emitting either half as a pair.
            if (
                drafted[0].builder.endswith(".in_paragraph_before()")
                and self.abilities
                and self.abilities[-1].ability.builder.startswith(
                    "Ability::rule_change("
                )
            ):
                first = self.abilities.pop()
                text = f"{first.text.removesuffix('.')} and {text}"
                following = tuple([*first.following, drafted[0], *following])
                drafted = [first.ability]
            self.abilities.append(
                Candidate(text, drafted[0], following=following, keyword=keyword)
            )
        except Unsupported as error:
            build.rollback(mark, uses)
            self.rejected.append(Clause(text, str(error), error.node_kind))

    def keyword(self, name: str, value: object) -> None:
        build = self.build
        mark, uses = build.mark(), set(build.uses)
        build.description = ""
        drops, splits = len(build.drops), len(build.splits)
        try:
            result = phase_draft.keywords.keyword(value, build)
        except Unsupported as error:
            build.rollback(mark, uses)
            self.rejected.append(Clause(build.description, str(error), error.node_kind))
            return
        added = len(build.drops) - drops
        self.drop_names.extend([name] * added)
        self.drop_matched.extend([False] * added)
        added = len(build.splits) - splits
        self.split_names.extend([name] * added)
        self.split_matched.extend([False] * added)
        # A reader that returns a flag, or None after adding to `build.casting`, has
        # said its whole Oracle line.
        if result is None or isinstance(result, str):
            if build.description:
                self.keyword_clauses.add(build.description)
            if result:
                build.flags.append(result)
            return
        self.attempt(build.description, lambda: [result], keyword=True)

    def card_field(self, name: str, value: object) -> None:
        missing = [
            key
            for key in phase_draft.card.keys(name, value)
            if key not in phase_draft.registry.CARD_FIELDS
        ]
        if missing:
            self.rejected.append(
                Clause(
                    "",
                    f"card.{name}: requires manual review",
                    (
                        ""
                        if name in {"non_ability_text", "parse_warnings"}
                        else f"card:{missing[0]}"
                    ),
                )
            )
            return
        build = self.build
        mark, uses = build.mark(), set(build.uses)
        try:
            read = phase_draft.card.read(name, value, build)
        except Unsupported as error:
            build.rollback(mark, uses)
            self.rejected.append(Clause("", str(error), error.node_kind))
            return
        for text, drafted in read:
            self.attempt(text, lambda drafted=drafted: [drafted])

    def trigger_lists(self, triggers: list[object]) -> set[int]:
        """Runs `TRIGGER_LISTS` over a face's whole `triggers` list, and returns the
        indexes the readers consumed."""
        consumed: set[int] = set()
        for reader in phase_draft.registry.TRIGGER_LISTS:
            nodes = [phase_draft.Node(raw, "trigger") for raw in triggers]
            build = self.build
            mark, uses = build.mark(), set(build.uses)
            try:
                found = reader(nodes, build)
            except Unsupported as error:
                build.rollback(mark, uses)
                self.rejected.append(Clause("", str(error), error.node_kind))
                continue
            if found is None:
                continue
            indexes, drafted = found
            if indexes & consumed:
                raise Unsupported("triggers: two readers consumed one trigger")
            consumed |= indexes
            text = "\n".join(
                dict.fromkeys(
                    str(nodes[index].fields.get("description") or "")
                    for index in sorted(indexes)
                )
            )
            self.attempt(text, lambda drafted=drafted: list(drafted))
        return consumed

    def dropped(self, field_name: str, raw: object) -> bool:
        """Whether a keyword reader marked this node as its own rule."""
        hit = False
        if isinstance(raw, dict):
            entry = cast(Json, raw)
            for index, drop in enumerate(self.build.drops):
                if drop(field_name, entry):
                    self.drop_matched[index] = True
                    hit = True
            hit = hit or any(
                drop(field_name, entry) for drop in self.build.optional_drops
            )
        return hit

    def split(self, field_name: str, raw: object) -> list[Json] | None:
        """The nodes a keyword reader rewrote this node into, if one did: none when the
        reader rejected the node, which is then recorded as rejected."""
        if not isinstance(raw, dict):
            return None
        for index, split in enumerate(self.build.splits):
            try:
                nodes = split(field_name, cast(Json, raw))
            except Unsupported as error:
                self.split_matched[index] = True
                description = str(cast(Json, raw).get("description") or "")
                self.rejected.append(Clause(description, str(error), error.node_kind))
                return []
            if nodes is not None:
                self.split_matched[index] = True
                return nodes
        return None

    def unmatched_drops(self) -> None:
        for name in dict.fromkeys(
            name
            for name, matched in zip(self.split_names, self.split_matched, strict=True)
            if not matched
        ):
            self.rejected.append(
                Clause(
                    "",
                    f"keyword:{name}: no Phase node it rewrites",
                    f"keyword:{name}.split",
                )
            )
        for name in dict.fromkeys(
            name
            for name, matched in zip(self.drop_names, self.drop_matched, strict=True)
            if not matched
        ):
            self.rejected.append(
                Clause(
                    "",
                    f"keyword:{name}: no Phase node spells out its rule",
                    f"keyword:{name}.expansion",
                )
            )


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
    """The card's expression. The abilities `build` hoisted for `delay(n)` follow the
    card's own, and each other part of `build` is emitted only when it is not empty."""
    build = build if build is not None else Build()
    face = render_diff.oracle_faces(record)[0]
    expression = f"Printed::{set_groups.camel(face.name)}"
    flags = [f"Keywords::{keyword}" for keyword in keywords]
    flags += [flag for flag in build.flags if flag not in flags]
    if flags:
        expression += f".keywords({flags[0]}"
        expression += "".join(f".union({flag})" for flag in flags[1:]) + ")"
    if build.cast_condition:
        expression += f".cast_only_if(&{build.cast_condition[1]})"
    if build.additional:
        expression += f".additional_cost(&[{', '.join(build.additional)}])"
    listed = [
        ability.expression(index) for index, ability in enumerate(abilities)
    ] + build.delayed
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
    expression += ".card()"
    if build.creating:
        expression += f".creating(&[{', '.join(build.creating)}])"
    return expression


def preamble(build: Build) -> str:
    """The `use` lines and card-local statics a draft needs above `pub static CARD`."""
    return "".join(f"{line}\n" for line in [*sorted(build.uses), *build.statics])


def without_ability_word(sentence: str) -> str:
    """Phase can omit the ability word when describing a trigger or an effect."""
    prefix, dash, body = sentence.partition("—")
    return body if dash and all(word.isalpha() for word in prefix.split()) else sentence


def compose(
    record: Json,
    entry: Json | None,
    fallback: Callable[[], tuple[Candidate, ...]],
    source_note: str = "",
) -> Draft:
    faces = render_diff.oracle_faces(record)
    if record.get("layout") != "normal" or len(faces) != 1:
        return Draft(
            "",
            (Clause(f"Layout {record.get('layout')}", "requires a manual definition"),),
        )
    oracle = faces[0]
    name = str(record["name"])
    context = render_diff.context_of(name, [oracle.name], oracle.spell)
    face = cast(list[Json], record["faces"])[0]
    types, _, subtypes = str(face.get("type_line", "")).partition(" — ")
    land_types = set(subtypes.split()) if "Land" in types.split() else set()
    try:
        phase = phase_candidates(entry, oracle, context, land_types)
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
        if match is None:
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
        if (
            any(ability.builder != SPELL for ability in body)
            or sum(bool(a.targets) for a in body) > 1
        ):
            unresolved.append(
                Clause(
                    oracle.text, "Spell clauses require manual ability or target wiring"
                )
            )
            covered = []
        elif body:
            effects = tuple(effect for ability in body for effect in ability.effects)
            targets = next((a.targets for a in body if a.targets), ())
            first = covered.index(body[0])
            covered = [
                *covered[:first],
                Ability(SPELL, effects, targets),
                *(
                    ability
                    for ability in covered[first + 1 :]
                    if ability in keyword_abilities
                ),
            ]
    code = (
        definition(record, covered, keywords, build)
        if covered
        or keywords
        or build.flags
        or build.cast_condition
        or build.casting
        or build.additional
        or not text
        else ""
    )
    return Draft(
        code,
        tuple(unresolved),
        source_note or phase.note,
        preamble(build) if code else "",
    )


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
        self, sources: card.Sources, renderer: render_diff.Renderer | None = None
    ) -> None:
        self.sources = sources
        self.renderer: render_diff.Renderer = renderer or render_diff.rendered

    @cached_property
    def phase(self) -> dict[str, Json] | str:
        return phase_data.read()

    @cached_property
    def files(self) -> dict[str, Path]:
        """The audited card files, whose abilities a draft may borrow. A file `just card
        ingest` wrote and nobody has read (it carries the Phase draft line) is left out: a
        draft never rests on another draft, and `just card recall` never finds a card's own
        old draft when it drafts the card again."""
        # Imported here: the ingest package imports this module.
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
        if phase_gap:
            return compose(
                record, None, lambda: self.fallback, "Phase reports a parse gap."
            )
        phase = self.phase
        name = str(record["name"])
        if isinstance(phase, str):
            return compose(record, None, lambda: self.fallback, phase)
        return compose(record, phase.get(name.lower()), lambda: self.fallback)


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
