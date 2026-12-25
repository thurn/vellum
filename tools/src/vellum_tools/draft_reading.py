"""What Phase's parse of one card face drafts: the candidates for its clauses and the nodes
`draft.phase_candidates` could not read."""

from __future__ import annotations

from collections.abc import Callable, Iterable
from dataclasses import dataclass, replace
from typing import cast

from . import card_store, phase_draft
from .phase_draft.registry import TriggerList

Json = card_store.Json
Ability = phase_draft.Ability
Build = phase_draft.Build
Unsupported = phase_draft.Unsupported


@dataclass(frozen=True)
class Clause:
    text: str
    reason: str
    node_kind: str = ""


@dataclass(frozen=True)
class Candidate:
    text: str
    ability: Ability
    card_name: str = ""
    # Abilities placed right after this one: the rest of a keyword or trigger that is
    # several abilities.
    following: tuple[Ability, ...] = ()
    keyword: bool = False
    # A static ability whose node leaves its own object out (`clause_text.excludes_self`).
    another: bool = False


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
        another: bool = False,
    ) -> None:
        """Adds the abilities `convert` returns as one candidate, or its rejection,
        leaving nothing of a rejected ability in `build`."""
        build = self.build
        mark, uses = build.mark(), set(build.uses)
        build.said, build.later_word = "", None
        try:
            if missing_description is not None:
                raise Unsupported(f"{missing_description}: missing description")
            drafted = convert()
            text = build.said or text
            if not drafted:
                raise Unsupported("Phase node: no ability")
            if build.later_word is not None:
                drafted[0] = replace(drafted[0], later_word=build.later_word)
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
                Candidate(
                    text,
                    drafted[0],
                    following=following,
                    keyword=keyword,
                    another=another,
                )
            )
        except Unsupported as error:
            build.rollback(mark, uses)
            self.rejected.append(
                Clause(build.said or text, str(error), error.node_kind)
            )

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
        self.expansion(name, value)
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

    def expansion(self, name: str, value: object) -> None:
        """Marks the nodes that the keyword `name`, which the face has, spells out."""
        expansions = phase_draft.registry.KEYWORD_EXPANSIONS
        if name in expansions:
            parameter = value.get(name) if isinstance(value, dict) else None
            self.build.optional_drops.extend(expansions.reader(name)(parameter))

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

    def lists(
        self, readers: Iterable[TriggerList], kind: str, entries: list[object]
    ) -> set[int]:
        """Runs `TRIGGER_LISTS` or `STATIC_LISTS` over a face's whole list, and returns
        the indexes the readers consumed."""
        consumed: set[int] = set()
        for reader in readers:
            nodes = [phase_draft.Node(raw, kind) for raw in entries]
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
                raise Unsupported(f"{kind}: two readers consumed one node")
            consumed |= indexes
            text = "\n".join(
                dict.fromkeys(
                    str(nodes[index].fields.get("description") or "")
                    for index in sorted(indexes)
                    # Phase's own note on a Spacecraft's creature static is no Oracle text.
                    if not str(nodes[index].fields.get("description")).startswith("CR ")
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
