"""What one card's translation shares across its abilities, and one drafted ability."""

from __future__ import annotations

import json
from collections.abc import Callable
from dataclasses import dataclass, field

from .node import Json, Unsupported

# A predicate over (Phase field, raw node) that a keyword reader adds to `Build.drops`.
Drop = Callable[[str, Json], bool]
# A keyword reader's rewrite of one Phase node (field, raw node) into the several nodes the
# face lists as abilities in its place, or None for a node it does not rewrite.
Split = Callable[[str, Json], list[Json] | None]


def token_face(record: Json) -> str:
    """The printed faces of a token record as one comparable text: two printings of a token
    with equal texts start the same `printed::token::` face."""
    return json.dumps(record.get("faces"), sort_keys=True)


@dataclass(frozen=True)
class Target:
    """What an effect's `target` field names: a `TargetSpec` to add to the ability when
    it is targeted, and the `Objects` or `Players` expression its effect acts on."""

    spec: str = ""
    objects: str = ""
    players: str = ""
    kind: str = ""


@dataclass(frozen=True)
class Scope:
    """What `effects.effect` was told about the effect being read: the ability's
    `duration`, the most an optional target set may hold, the keyword a pump shares
    with its targets, and whether `player_scope` makes the effect act on each player."""

    duration: object = None
    up_to: int = 0
    keyword: str = ""
    all_players: bool = False
    distribute: object = None
    multi_target: object = None


@dataclass
class Build:
    """What one card's translation shares across its abilities.

    `draft.definition` emits each face-level and card-level part only when it is not
    empty: `Printed::X.keywords(..).additional_cost(&[..]).abilities(&[..])
    .casting(&[..]).excepts(&[..]).grants(&[..]).card().creating(&[..])`, with `statics` above `pub static CARD` and
    `uses` after the prelude import.
    """

    # TargetSpec expressions of the ability being built; the index is its SpecIx.
    targets: list[str] = field(default_factory=list)
    # Abilities hoisted into the face's `.grants(&[...])`.
    grants: list[str] = field(default_factory=list)
    # Abilities for `delay(<index>)`, listed after the card's own abilities.
    delayed: list[str] = field(default_factory=list)
    # The Oracle text of the ability or trigger being read, or its parent's for a
    # sub-ability without one. Readers that decide from wording read this, never the
    # whole card's Oracle text. A keyword reader sets it to the line it read.
    description: str = ""
    # Whether the ability being read is marked optional, and whether its effect reader
    # already says "you may" itself (a hidden choice), so compose adds no `may(..)`.
    optional: bool = False
    chose_itself: bool = False
    # The face's "Cast this spell only …" line and its Condition expression.
    cast_condition: tuple[str, str] | None = None
    # `CastingOption` expressions for the face's `.casting(&[..])`.
    casting: list[str] = field(default_factory=list)
    # `CostPart` expressions for the face's `.additional_cost(&[..])`: "As an additional
    # cost to cast this spell, ...".
    additional: list[str] = field(default_factory=list)
    # Oracle lines that a face-level part (an additional cost, a casting option) says in
    # full. `draft.compose` skips them as it does a keyword's line.
    face_lines: list[str] = field(default_factory=list)
    # `CopyException` expressions for the face's `.excepts(&[..])`.
    excepts: list[str] = field(default_factory=list)
    # Token and designation definitions (`&SERVO`) for `.creating(&[..])`, which is a
    # method of `CardDef` and so follows `.card()`.
    creating: list[str] = field(default_factory=list)
    # `Keywords::` constants merged into the face's `.keywords(..)`.
    flags: list[str] = field(default_factory=list)
    # The store's records of the tokens the card makes, read on demand by a `Token`
    # reader that must find the record of the token it creates.
    made_tokens: Callable[[], list[Json]] = field(default=lambda: [])
    # The card's name, which a token line in the file names so the build script picks the
    # printing of the token that this card links, where the store has several of that name.
    card_name: str = ""
    # The distinct `token_face`s of the token printings of one name that the cards of this
    # card's crate link. A crate has one `printed::token::` constant per token name, which
    # the crate's build script takes from the printings its cards link, so a token whose
    # name the crate's cards link in printings that differ fails the whole crate's build.
    crate_token_faces: Callable[[str], frozenset[str]] = field(
        default=lambda _: frozenset()
    )
    # Whole `use` lines emitted after the prelude import.
    uses: set[str] = field(default_factory=set)
    # Card-local `static` declarations emitted above `pub static CARD`.
    statics: list[str] = field(default_factory=list)
    # A keyword reader marks the Phase node that only spells out its own rule.
    # `draft.phase_candidates` reads `keywords` first, skips each node a predicate
    # matches, and rejects the card with `keyword:<Name>.expansion` when one matches
    # nothing.
    drops: list[Drop] = field(default_factory=list)
    # An expansion that Phase only includes for some cards with the keyword.
    optional_drops: list[Drop] = field(default_factory=list)
    # A keyword reader that makes one Phase node into several abilities adds a `Split`.
    # `draft.phase_candidates` drafts each node it returns, the first as the candidate and
    # the rest placed right after it, and rejects the card with `keyword:<Name>.split`
    # when it matches no node. Cleave's reader makes the bracketed and the cleaved text.
    splits: list[Split] = field(default_factory=list)
    # The face's Oracle text split into lines after `render_diff.strip_reminder_text`.
    # A reader uses it only to find its own node's line.
    oracle_lines: list[str] = field(default_factory=list)
    # Further abilities of a keyword that is several abilities. `phase_candidates`
    # places them right after the keyword's own ability, in order.
    following: list[str] = field(default_factory=list)
    # How many abilities `phase_candidates` has accepted for the face so far.
    placed: int = 0
    # Whether the face's mana cost has {X}, which a keyword that reads X (ravenous) needs.
    has_x: bool = False
    # Phase's `card_type` of the card: its `supertypes`, `core_types` and `subtypes`. A
    # reader that takes its subject from the wording ("Enchanted creature") checks it here.
    card_type: object = None
    is_spell: bool = False
    additional_cost: object = None
    # Set by `effects.effect` for the reader of the effect being read.
    scope: Scope = field(default_factory=Scope)
    # The `mode` of the trigger being read, or "" outside a triggered ability. Amounts that
    # read the triggering event decide from it.
    trigger_mode: str = ""
    # Whether the trigger being read has Phase's `OncePerTurn` constraint, which the generic
    # trigger reader applies after the mode's reader returns.
    trigger_once: bool = False
    # The `valid_card` of the trigger being read (Phase's JSON, or None), which says what
    # the triggering object is. A `ParentTarget` in the effect of a trigger with no target
    # decides from it.
    trigger_card: object = None
    # The Phase `type` of each effect already read in the ability being built, in order.
    chain: list[str] = field(default_factory=list)
    # For each effect already read, its `type`, the tag of its `target` and its
    # `destination`, so that a later `ParentTarget` can tell what the link before acted on.
    links: list[tuple[str, str, str]] = field(default_factory=list)
    # Where the ability's one target went, once an earlier link moved it: "" while it is
    # still where it was targeted, "exiled" after an exile and "left" after any other move
    # off the battlefield (destroy, sacrifice, return to hand, counter). A later link that
    # reads `ParentTarget` decides from this whether `target()` still names the object.
    moved: str = ""
    # The Phase `type` of the effect being read, so that a target reader knows what acts on
    # the target it returns.
    consumer: str = ""
    # The mana cost of a trigger's `unless_pay` ("sacrifice it unless you pay {1}") while the
    # trigger's effect is read, or "". The effect reader that Phase left without a target
    # ("Sacrifice" of `ParentTarget`) names the permanent with the ability.
    unless_pay: str = ""
    # The `type` of each cost of the activated ability being built, and whether its cost has {X}.
    cost_types: list[str] = field(default_factory=list)
    cost_has_x: bool = False
    # What the effect being read acts on, so that an amount it reads can find its target.
    subject: Target | None = None

    def add_target(self, spec: str) -> int:
        """Appends a TargetSpec expression and returns its SpecIx."""
        self.targets.append(spec)
        return len(self.targets) - 1

    def parent_target(self) -> int:
        """The SpecIx of the last target added, for Phase's `ParentTarget`."""
        if not self.targets:
            raise Unsupported("target: no parent target", "target:ParentTarget")
        return len(self.targets) - 1

    def new_ability(self) -> None:
        """Starts the targets of the next top-level ability."""
        self.targets = []
        self.chain = []
        self.links = []
        self.moved = ""
        self.consumer = ""
        self.cost_types = []
        self.cost_has_x = False
        self.subject = None

    def next_index(self) -> int:
        """The index the next ability will have among the face's abilities, counting
        the pending `following` abilities, in the order `phase_candidates` reads Phase's
        lists."""
        return self.placed + len(self.following)

    def mark(self) -> tuple[int, ...]:
        """The sizes of the card-level parts, so a rejected ability leaves none behind."""
        return tuple(
            len(part)
            for part in (
                self.grants,
                self.delayed,
                self.casting,
                self.additional,
                self.face_lines,
                self.excepts,
                self.creating,
                self.flags,
                self.statics,
                self.drops,
                self.optional_drops,
                self.splits,
                self.following,
            )
        )

    def rollback(self, mark: tuple[int, ...], uses: set[str]) -> None:
        for part, size in zip(
            (
                self.grants,
                self.delayed,
                self.casting,
                self.additional,
                self.face_lines,
                self.excepts,
                self.creating,
                self.flags,
                self.statics,
                self.drops,
                self.optional_drops,
                self.splits,
                self.following,
            ),
            mark,
            strict=True,
        ):
            del part[size:]
        self.uses = set(uses)


@dataclass(frozen=True)
class Ability:
    """One ability's builder and effects, which can be combined for a spell."""

    builder: str
    effects: tuple[str, ...] = ()
    targets: tuple[str, ...] = ()
    relative_index: tuple[int, int] | None = None

    @classmethod
    def with_relative_index(cls, builder: str, index: int, offset: int) -> Ability:
        """A builder that refers to itself or a neighboring ability in the face."""
        return cls(builder, relative_index=(index, offset))

    def effect_expression(self) -> str:
        """The effect body alone, for an inline effect or a static shared by abilities."""
        if len(self.effects) > 1:
            return f"sequence(&[{', '.join(self.effects)}])"
        return self.effects[0] if self.effects else ""

    def expression(self, index: int | None = None) -> str:
        builder = self.builder
        if self.relative_index is not None:
            original_index, offset = self.relative_index
            builder = builder.replace(
                "$INDEX", str((original_index if index is None else index) + offset)
            )
        if len(self.targets) == 1:
            builder += f".target(&{self.targets[0]})"
        elif self.targets:
            builder += f".targeting(&[{', '.join(self.targets)}])"
        result = self.effect_expression()
        if not result:
            return builder
        if not self.targets and builder == "Ability::triggered(&Trigger::ENTERS)":
            return f"when_enters(&{result})"
        if not self.targets and builder == "Ability::triggered(&Trigger::ATTACKS)":
            return f"whenever_attacks(&{result})"
        return f"{builder}.effect(&{result})"
