"""What one card's translation shares across its abilities, and one drafted ability."""

from __future__ import annotations

import re

import json
from collections.abc import Callable
from dataclasses import dataclass, field
from typing import cast

from .. import set_groups
from .node import Json, Unsupported
from .target_counts import TargetCounts

# A predicate over (Phase field, raw node) that a keyword reader adds to `Build.drops`.
Drop = Callable[[str, Json], bool]
# A keyword reader's rewrite of one Phase node (field, raw node) into the several nodes the
# face lists as abilities in its place, or None for a node it does not rewrite.
Split = Callable[[str, Json], list[Json] | None]


# The face fields the build script's printed face reads (`face_source` in
# `engine/crates/vellum_card_build/src/printed.rs`), and the words of a face's text that
# change it.
FACE_FIELDS = (
    "name",
    "mana_cost",
    "type_line",
    "colors",
    "color_indicator",
    "power",
    "toughness",
    "loyalty",
    "defense",
)
FACE_WORDS = ("changeling", "devoid", "prototype", "+ |")


def token_face(record: Json, name: str) -> str:
    """The printed face of the token `name` that a token record holds, as one comparable
    text: two printings with equal texts start the same `printed::token::` face. It holds
    what the build script's `token_face` reads (`vellum_card_build`'s `printed.rs`): of two
    tokens printed on one card, the face named `name`; of a double-faced token that
    transforms, both faces; of another double-faced token, its front. A face's keywords are
    not part of it: a card file adds a token's keywords itself."""
    faces = [
        f for f in cast(list[Json], record.get("faces") or []) if isinstance(f, dict)
    ]
    layout = record.get("layout")
    if layout == "flip" and all(
        str(f.get("type_line", "")).startswith("Token") for f in faces
    ):
        faces = [f for f in faces if f.get("name") == name]
    elif layout == "double_faced_token" and not (
        faces and "Transform this" in str(faces[0].get("oracle_text") or "")
    ):
        faces = faces[:1]
    kept: list[dict[str, object]] = []
    for face in faces:
        text = str(face.get("oracle_text") or "").lower()
        fields: dict[str, object] = {k: face.get(k) for k in FACE_FIELDS}
        fields["words"] = [w for w in FACE_WORDS if w in text]
        kept.append(fields)
    return json.dumps(kept, sort_keys=True)


def token_constant(name: str, face: str, faces: frozenset[str]) -> str:
    """The `printed::token::` constant of the face `face` (a `token_face`) of the token
    `name`, among `faces`, the distinct faces of that name the cards of its crate link.

    The build script's `vellum_card_build::tokens` spells the same: the bare constant of
    the name when it has one face, else the name's constant with a suffix of the colors
    (`W`, `U`, `B`, `R`, `G`, or `C` for none), the power and toughness (`6_6`) and the type
    line without "Token", only as far as needed to tell the faces apart."""
    bare = set_groups.constant(name)
    every = sorted(faces | {face})
    if len(every) == 1:
        return bare
    parts = {f: suffix_parts(name, f) for f in every}
    for depth in (1, 2, 3):
        suffixes = {f: "_".join(p for p in parts[f][:depth] if p) for f in every}
        if len(set(suffixes.values())) == len(every):
            return f"{bare}_{suffixes[face]}"
    raise Unsupported(
        f"Token: printings of {name!r} differ in more than colors, power and toughness, "
        "and type line",
        "effect:Token.printings",
    )


def suffix_parts(name: str, face: str) -> tuple[str, str, str]:
    """The colors, power and toughness, and type line without "Token" of the face of a
    `token_face` named `name`, or of its front, as a suffix spells them."""
    faces = cast(list[Json], json.loads(face))
    named = [f for f in faces if isinstance(f, dict) and f.get("name") == name]
    first = cast(Json, (named or faces or [{}])[0])
    indicator = first.get("color_indicator")
    colors = cast(
        list[str],
        indicator if isinstance(indicator, list) else first.get("colors") or [],
    )
    letters = "".join(c for c in "WUBRG" if c in colors) or "C"
    power, toughness = first.get("power"), first.get("toughness")
    strength = (
        f"{stat(str(power))}_{stat(str(toughness))}"
        if power is not None and toughness is not None
        else ""
    )
    line = str(first.get("type_line", "")).strip()
    line = line.removeprefix("Token").strip()
    return letters, strength, set_groups.constant(line) if line else ""


def stat(value: str) -> str:
    """A power or toughness as a constant can spell it: its letters and digits, `*` as X."""
    spelled = "".join(
        c for c in value.replace("*", "X") if c.isascii() and c.isalnum()
    ).upper()
    return spelled or "X"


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
    `duration`, how many targets it has when that is not exactly one, the keyword a pump
    shares with its targets, and the `Players` expression of the players that
    `player_scope` makes follow the instruction, or None for the controller."""

    duration: object = None
    up_to: TargetCounts | None = None
    keyword: str = ""
    all_players: str | None = None
    # Whether the ability's `multi_target` counts the target this effect adds.
    counted: bool = False

    @property
    def distribute(self) -> object:
        """What is divided among the targets, or None."""
        return self.up_to.distribute if self.up_to is not None else None


@dataclass(frozen=True)
class Link:
    """The ability node, or later link of a sub-ability chain, whose field an
    `ABILITY_FIELDS` reader reads."""

    # The whole raw node.
    raw: object
    # Its Phase `kind`: "Spell" or "Activated".
    kind: object
    # Whether it is a later link of a chain, and not the ability itself.
    later: bool
    # The builder of the triggered ability it belongs to, or "".
    trigger: str
    # The Phase `type` of its effect.
    effect: object
    # The raw next link of the chain, or None.
    next: object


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
    # Whether the ability being built is the card's spell ability, not a triggered one.
    of_spell: bool = False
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
    # The `multi_target` counts of the link being read, which a reader of objects chosen
    # as it resolves takes by setting this to None.
    chosen_counts: TargetCounts | None = None
    # The Oracle lines an ability's reader found it to say, where they are more than Phase's
    # description of it: a modal ability's header and "•" lines. Set for one attempt.
    said: str = ""
    # `Ability.later_word` of the ability being read. Set for one attempt.
    later_word: tuple[str, str] | None = None
    # Whether the link being read chooses its objects as it resolves, and at random; and
    # the links after it.
    at_resolution: bool = False
    random_choice: bool = False
    chain_after: object = None
    # How often the link's instruction is done, whether another player is the one who may
    # take it, and whether a reader has taken that player's whole search.
    repeat_for: object = None
    may_by_other: bool = False
    searched: bool = False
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
    # card's crate link, with files or not. When they differ, the crate's build script names
    # each with a suffixed `printed::token::` constant (`token_constant`).
    crate_token_faces: Callable[[str], frozenset[str]] = field(
        default=lambda _: frozenset()
    )
    # Whole `use` lines emitted after the prelude import.
    uses: set[str] = field(default_factory=set)
    # Card-local `static` declarations emitted above `pub static CARD`.
    statics: list[str] = field(default_factory=list)
    # The values of the face's `Protection` keywords, which Oracle prints several to a
    # line: a `KEYWORD_FINISHERS` reader writes their abilities once all are read.
    protections: list[object] = field(default_factory=list)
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
    # What a reader noted about the ability being read for a later one of its readers.
    noted: dict[str, object] = field(default_factory=dict)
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
    # How many targets' filters named the player the trigger carries, which their
    # `TargetSpec` says (`bridge/b13_controllers.py`).
    carried_targets: int = 0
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
    # Whether the ability being built works in a graveyard (a Graveyard SelfRef exile
    # cost or a "return this card from your graveyard to your hand" bounce), and whether
    # its cost acts on itself in a non-graveyard zone.
    in_graveyard: bool = False
    # Set while a trigger of a card in a graveyard is read: its zone is already said.
    graveyard_trigger: bool = False
    # The `origin` and `destination` of the zone change the trigger being read listens
    # for, or None for any other trigger.
    zone_change: tuple[object, object] | None = None
    # The number of links at which a `forward_result` move has been read, or 0: the links
    # after it name what it moved.
    forwarded: int = 0
    non_graveyard_cost: bool = False
    # Whether the trigger being read is this permanent's own "dies" one, so that "it" is
    # the card it became in its owner's graveyard.
    self_dies: bool = False
    # What the effect being read acts on, so that an amount it reads can find its target.
    subject: Target | None = None
    # "Opponent" or "player" while a target "that player controls" is read for each one.
    per_player: str = ""

    def add_target(self, spec: str) -> int:
        """Appends a TargetSpec expression and returns its SpecIx."""
        self.targets.append(spec)
        return len(self.targets) - 1

    def pay_for_targets(self, first: int, kind: str) -> None:
        """Marks the targets from `first` on as ones the spell has only if the cost `kind`,
        a `CastingKind`, was paid (CR 702.33g)."""
        self.targets[first:] = [
            f"{spec}.if_paid(CastingKind::{kind})" for spec in self.targets[first:]
        ]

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
        self.in_graveyard = False
        self.forwarded = 0
        self.non_graveyard_cost = False
        self.subject = None
        self.per_player = ""
        self.at_resolution = self.random_choice = False
        self.repeat_for = None
        self.may_by_other = self.searched = False

    def graveyard_zone(self, builder: str, kind: object, trigger: str) -> str:
        """Attach `.in_graveyard()` to a confirmed graveyard ability, or reject conflicts."""
        if self.graveyard_trigger:
            return builder
        if (
            "return this card from your graveyard to your hand"
            in self.description.lower()
            and not self.in_graveyard
        ):
            raise Unsupported(
                "ability: graveyard return wording without Bounce of SelfRef",
                "ability.zone@graveyard",
            )
        if not self.in_graveyard:
            return builder
        if kind == "Activated" and not trigger:
            if self.non_graveyard_cost:
                raise Unsupported(
                    "ability: graveyard zone conflicts with cost",
                    "ability.zone@graveyard",
                )
            return f"{builder}.in_graveyard()"
        if trigger and ".in_graveyard()" in trigger:
            return builder
        raise Unsupported(
            "ability: graveyard zone conflicts with ability zone",
            "ability.zone@graveyard",
        )

    def next_index(self) -> int:
        """The index the next ability will have among the face's abilities, counting
        the pending `following` abilities, in the order `phase_candidates` reads Phase's
        lists."""
        return self.placed + len(self.following)

    def mark(self, *, named: bool = True) -> tuple[int, ...]:
        """The sizes of the card-level parts, so a rejected ability leaves none behind.
        Without `named`, the parts an expression reaches by name are left out."""
        return tuple(
            len(part)
            for part in (
                self.grants,
                self.delayed,
                self.casting,
                self.additional,
                self.face_lines,
                self.excepts,
                self.flags,
                self.drops,
                self.optional_drops,
                self.splits,
                self.following,
                *((self.creating, self.statics) if named else ()),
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
                self.flags,
                self.drops,
                self.optional_drops,
                self.splits,
                self.following,
                self.creating,
                self.statics,
            ),
            mark,
            strict=True,
        ):
            del part[size:]
        self.uses = set(uses)


# The marks of `draft_wording.join_marks`.
JOIN_MARK: re.Pattern[str] = re.compile(
    r"\.says_you\(\)|\.joined\(\s*&\[[^\]]*\],?\s*\)"
)


def put_onto(
    build: Build,
    objects: str,
    player: str = "",
    tapped: bool = False,
    attacking: str = "",
) -> str:
    """The `put_onto_battlefield(..)` of `objects`, under `player`'s control when one is
    given. It writes a `PutOnto` literal only for what the helper leaves at its default, so
    a new field of the struct keeps the helper's value."""
    base = (
        f"onto_battlefield_under({objects}, {player})"
        if player
        else f"onto_battlefield({objects})"
    )
    changes: list[str] = []
    if tapped:
        changes.append("tapped: true")
    if attacking:
        changes.append(f"attacking: {attacking}")
    if not changes:
        return f"put_onto_battlefield(&{base})"
    build.uses.add("use vellum_card::PutOnto;")
    return f"put_onto_battlefield(&PutOnto {{ {', '.join(changes)}, ..{base} }})"


@dataclass(frozen=True)
class Ability:
    """One ability's builder and effects, which can be combined for a spell."""

    builder: str
    effects: tuple[str, ...] = ()
    targets: tuple[str, ...] = ()
    relative_index: tuple[int, int] | None = None
    # The ability or flavor word the face prints before it, when no builder says it.
    flavor_word: str = ""
    # The `FlavorWord` constructor and word ("" for none) of a later sentence of it
    # (`bridge/b15_instead.py`).
    later_word: tuple[str, str] | None = None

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
        # The marks that only join the text leave the shorthand as it is.
        plain = JOIN_MARK.sub("", builder)
        marks = "".join(JOIN_MARK.findall(builder))
        if not self.targets and plain == "Ability::triggered(&Trigger::ENTERS)":
            return f"when_enters(&{result}){marks}"
        if not self.targets and plain == "Ability::triggered(&Trigger::ATTACKS)":
            return f"whenever_attacks(&{result}){marks}"
        return f"{builder}.effect(&{result})"
