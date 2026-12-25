"""The registries through which every reader dispatches on a Phase tag.

A family module or a bridge module adds a reader by registering it here when it is
imported, so that no ticket edits another's module to add one. Registering a key twice
raises `RegistryError` at import.
"""

from __future__ import annotations

from collections.abc import Callable, Iterator
from dataclasses import dataclass
from typing import Generic, Protocol, TypeVar

from .build import Ability, Build, Drop, Link, Target
from .node import Json, Node, Unsupported, node_kind
from .target_counts import TargetCounts

R = TypeVar("R")


class RegistryError(Exception):
    """Two modules registered a reader for the same key."""


class Registry(Generic[R]):
    """Readers keyed by a Phase tag.

    `field` is the Phase field the key comes from. `category` is the prefix of the node
    kind a miss reports, when the coverage report has long used another word for it.
    `bridge_only` marks a registry that no family module fills yet.
    """

    def __init__(
        self, field: str, category: str = "", *, bridge_only: bool = False
    ) -> None:
        self.field = field
        self.category: str = category or field
        self.bridge_only = bridge_only
        self.readers: dict[str, R] = {}

    def register(self, key: str, reader: R) -> R:
        if key in self.readers:
            raise RegistryError(f"{self.category}: {key!r} is already registered")
        self.readers[key] = reader
        return reader

    def reader(self, key: object) -> R:
        if isinstance(key, str) and key in self.readers:
            return self.readers[key]
        raise Unsupported(
            f"{self.category}: unsupported {key}", node_kind(self.category, key)
        )

    def __contains__(self, key: object) -> bool:
        return isinstance(key, str) and key in self.readers

    def __iter__(self) -> Iterator[str]:
        return iter(self.readers)

    def __len__(self) -> int:
        return len(self.readers)


class Ordered(Generic[R]):
    """Readers tried in the order they were added, each returning None to decline."""

    def __init__(self, name: str, *, bridge_only: bool = False) -> None:
        self.field = name
        self.bridge_only = bridge_only
        self.readers: list[R] = []

    def add(self, reader: R) -> R:
        if reader in self.readers:
            raise RegistryError(f"{self.field}: {reader!r} is already registered")
        self.readers.append(reader)
        return reader

    def __iter__(self) -> Iterator[R]:
        return iter(self.readers)

    def __len__(self) -> int:
        return len(self.readers)


# An effect, a quantity, a condition, a filter property or a modification: the Vellum
# expression for the node.
Reader = Callable[[Node, Build], str]
# A target node and how many targets there are, or None for exactly one.
TargetReader = Callable[[Node, Build, TargetCounts | None], Target]
# Folds a whole sub-ability chain into one effect, or declines with None.
Fold = Callable[[list[Node], Build], str | None]
# The modification expressions of one continuous effect and its ability's Oracle text, folded.
ModificationFold = Callable[[list[str], str], list[str]]
# The first links of a chain as one effect, and the chain left after them: the body, its
# duration, the raw chain after it, and whether the body is a later link.
PrefixFold = Callable[[Node, object, object, Build, bool], tuple[str, object] | None]
# A raw duration tag.
DurationReader = Callable[[object, Build], str]
# A trigger node; one trigger can become several abilities in one paragraph.
TriggerReader = Callable[[Node, Build], list[Ability]]
# A `TargetOnly` head, its ability's build, the links after it, the ability's `duration`,
# `up_to`, "optional" and condition: the effects of the whole chain, or None to decline.
TargetHead = Callable[
    [Node, Build, object, object, TargetCounts | None, bool, str],
    tuple[str, ...] | None,
]
# A `controller` of a `Typed` filter other than you and opponents, told whether the filter
# is a target's: the filter it adds, or "".
ControllerReader = Callable[[Build, bool], str]
# A node that Vellum states as a change to the ability expression it is given.
Modifier = Callable[[Node, Build, str], str]
# A replacement or static ability node.
AbilityReader = Callable[[Node, Build], Ability]
# A cost node: its mana cost and its other cost parts.
CostReader = Callable[[Node, Build], tuple[str, list[str]]]
# An activation or casting restriction and the ability expression it limits.
RestrictionReader = Callable[[Node, str], str]
# A keyword's payload: a `Keywords::` constant, the ability it is, or None for a keyword
# the reader added to the face's casting options (`Build.casting`).
KeywordReader = Callable[[object, Build], Ability | str | None]
# The candidates of the keywords a face's readers held: each Oracle text and the reader
# of its abilities.
KeywordFinisher = Callable[[Build], list[tuple[str, Callable[[], list[Ability]]]]]
# A mana `produced` node and the cost expression: the whole mana ability.
ProducedReader = Callable[[Node, Build, str], str]
# A card-level field's value: the abilities it adds and the Oracle text of each.
CardFieldReader = Callable[[object, Build], list[tuple[str, Ability]]]
# A face's whole `triggers` list: the indexes consumed and their abilities, or None.
# The ability's build and how many permanents are sacrificed: who sacrifices them.
SacrificerReader = Callable[[Build, int], str]
# A trigger's reader and the reader around it that reads what it refuses.
TriggerWrapper = Callable[[TriggerReader], TriggerReader]
TriggerList = Callable[[list[Node], Build], tuple[set[int], list[Ability]] | None]


# Takes the expression of one instruction and returns it with something around it.
Wrapper = Callable[[str], str]


@dataclass(frozen=True)
class OnAbility:
    """What a field adds to the activated ability itself rather than to its instruction."""

    # Appended to the expression that starts the ability.
    suffix: str = ""
    # The expression that starts it in place of `Ability::activated(..)`, from that one.
    builder: Callable[[str], str] | None = None
    # The activation restrictions the builder says itself, which Phase lists again.
    covers: tuple[object, ...] = ()


# The value of one field of an ability node, and the ability or link that has it: what the
# field adds around the instruction, or None when it changes nothing there. It runs before
# the ability's cost and effect are read, so it can also leave a fact on the `Build`.
AbilityFieldReader = Callable[[object, Build, Link], Wrapper | OnAbility | None]


# A creature token's abilities as `Ability` expressions, with the check of the store record
# the token is matched to, or None for a token without any.
TokenAbilities = tuple[list[str], Callable[[dict[str, object]], None]]
TokenAbilityReader = Callable[[Node, Build], TokenAbilities | None]


# A trigger node with a field of its own, its `execute` and the ability's build: the
# `execute` to read in its place, and the `Build.unless_pay` mark while it is read.
TriggerFieldReader = Callable[
    [Node, dict[str, object], Build], tuple[dict[str, object], str]
]


class TriggerRegistry(Registry[TriggerReader]):
    """Trigger readers can validate their node before common modifiers are consumed."""

    def __init__(self) -> None:
        super().__init__("mode", "trigger")
        self.validators: dict[str, Callable[[Node], None]] = {}

    def register(
        self,
        key: str,
        reader: TriggerReader,
        *,
        validate: Callable[[Node], None] | None = None,
    ) -> TriggerReader:
        super().register(key, reader)
        if validate is not None:
            self.validators[key] = validate
        return reader

    def validate(self, mode: object, node: Node) -> None:
        validator = self.validators.get(mode) if isinstance(mode, str) else None
        if validator is not None:
            validator(node)


# The fields of an ability node that a reader may be registered for, in the order their
# wrappers apply: the first is innermost. All of them go inside the ability's "you may" and
# its condition.
ABILITY_FIELD_ORDER: tuple[str, ...] = (
    # What the instruction acts on, and how that is chosen.
    "target_prompt",
    "target_choice_timing",
    "target_selection_mode",
    "target_chooser",
    "target_constraints",
    "forward_result",
    "consumes_source",
    # A payment that stops the instruction.
    "unless_pay",
    # Who may have it done, and how often it is done.
    "optional_player",
    "optional_for",
    "starting_with",
    "repeat_for",
    "repeat_timing",
    "repeat_until",
    # Facts about the whole ability, which leave the instruction as it is.
    "activation_zone",
    "activator_filter",
    "ability_tag",
    "cost_reduction",
    "min_x_value",
    "announced_x",
    "cant_be_copied",
    "pawprint_row",
    # How Phase joined the links of the chain.
    "sub_link",
    "instruction_join",
    "sibling_condition",
    "entry_onset",
    "printed_clause",
    "declares_chosen_group",
    "reads_chosen_group",
    "declares_return_result",
    "reads_return_result",
    "is_mana_ability",
)


class AbilityFieldRegistry(Registry[AbilityFieldReader]):
    """Readers keyed by a field of an ability node, each with a place in
    `ABILITY_FIELD_ORDER`."""

    def __init__(self) -> None:
        super().__init__("abilities", "ability", bridge_only=True)

    def register(self, key: str, reader: AbilityFieldReader) -> AbilityFieldReader:
        if key not in ABILITY_FIELD_ORDER:
            raise RegistryError(f"ability.{key}: add it to ABILITY_FIELD_ORDER")
        return super().register(key, reader)


def duration_key(value: object) -> object:
    """A duration's key in `DURATIONS`: the tag itself (`"UntilEndOfTurn"`), or the one key
    of a duration with data (`{"ForAsLongAs": {...}}` is `"ForAsLongAs"`)."""
    if isinstance(value, dict) and len(value) == 1:
        return next(iter(value))
    return value


TARGETS: Registry[TargetReader] = Registry("target")
PROPERTIES: Registry[Reader] = Registry("properties", "target_property")
CONTROLLERS: Registry[ControllerReader] = Registry(
    "controller", "target.controller", bridge_only=True
)
QUANTITIES: Registry[Reader] = Registry("qty")
CONDITIONS: Registry[Reader] = Registry("condition", bridge_only=True)
EFFECTS: Registry[Reader] = Registry("effect")
FOLDS: Ordered[Fold] = Ordered("sub_ability", bridge_only=True)
# Reads the first links of a chain as one effect and hands back the rest of the chain.
PREFIX_FOLDS: Ordered[PrefixFold] = Ordered("sub_ability", bridge_only=True)
TARGET_HEADS: Ordered[TargetHead] = Ordered("effect", bridge_only=True)
ABILITY_FIELDS = AbilityFieldRegistry()
# Given an effect's type, its node and the build: the reader to use in place of the
# `EFFECTS` one, for objects chosen as the ability resolves, or None.
EFFECT_CHOICES: Ordered[Callable[[str, Node, Build], Reader | None]] = Ordered(
    "effect", bridge_only=True
)
# The reader of an ability's `multi_target`, keyed by that field's name: its counts.
TARGET_COUNTS: Registry[Callable[[object, bool], TargetCounts]] = Registry(
    "multi_target", bridge_only=True
)
# Keyed by the type of an effect that acts on every target of an instance of "target":
# gives the target its reader added, after that many earlier ones, its counts.
TARGET_SETS: Registry[Callable[[Build, int, TargetCounts], None]] = Registry(
    "effect", "ability.multi_target", bridge_only=True
)
DURATIONS: Registry[DurationReader] = Registry("duration")
# A play permission's own `duration` other than `UntilEndOfTurn`, which the
# `GrantCastingPermission` reader reads itself: the `Duration::` expression, once the
# reader has checked that the ability's wording says that duration.
PERMISSION_DURATIONS: Registry[DurationReader] = Registry(
    "duration", "permission_duration", bridge_only=True
)
TRIGGERS = TriggerRegistry()
# Keyed by a field of a trigger node that changes how its `execute` is read.
TRIGGER_FIELDS: Registry[TriggerFieldReader] = Registry(
    "trigger", "trigger_field", bridge_only=True
)
TRIGGER_WRAPPERS: Ordered[TriggerWrapper] = Ordered("trigger_wrapper", bridge_only=True)
# How many links of the chain after a link its condition (`condition`) or its "you may"
# (`optional`) covers: from the Oracle text, the raw condition and the chain.
CHAIN_SPANS: Registry[Callable[..., int]] = Registry(
    "sub_ability", "chain_span", bridge_only=True
)
# Writes a link and the next, joined by the next's `instruction_join`, keyed by its value.
JOINS: Registry[Callable[..., tuple[str, ...]]] = Registry(
    "sub_ability", "ability.instruction_join", bridge_only=True
)
# The `Condition` expression of a top-level ability's `condition` that is no gate, keyed
# by "ability".
LATE_CONDITIONS: Registry[Callable[..., str]] = Registry(
    "condition", "late_condition", bridge_only=True
)
# Whether that condition is a triggered ability's intervening "if", keyed by "ability".
INTERVENING_IFS: Registry[Callable[[str, Build], bool]] = Registry(
    "condition", "intervening_if", bridge_only=True
)
# `OncePerTurn` is keyed by its wording: `OncePerTurn:only-once`,
# `OncePerTurn:first-time` or `OncePerTurn:do-once` (see `triggers.constraint_key`).
CONSTRAINTS: Registry[Modifier] = Registry("constraint", bridge_only=True)
# Keyed `"<trigger mode>+<condition type>"`: reads the whole trigger.
TRIGGER_QUALIFIERS: Registry[TriggerReader] = Registry(
    "condition", "trigger_condition", bridge_only=True
)
REPLACEMENTS: Registry[AbilityReader] = Registry("event", "replacement")
MODIFICATIONS: Registry[Reader] = Registry(
    "modifications", "modification", bridge_only=True
)
# Folds the modification expressions of one continuous effect, in order, with the Oracle
# text of its ability, into fewer parts: several "lose [keyword]" into one.
MODIFICATION_FOLDS: Ordered[ModificationFold] = Ordered(
    "modifications", bridge_only=True
)
STATIC_MODES: Registry[AbilityReader] = Registry("mode", "static", bridge_only=True)
# A static mode whose reader also reads the ability's own `condition`, because the wording
# decides what the condition means: Phase writes "This creature can't attack or block
# unless you control another Giant." with the condition that lifts the rule, as it writes
# "as long as" with the condition that keeps it. `statics.static` hands the whole static
# ability to it before reading any condition.
CONDITIONED_STATIC_MODES: Registry[AbilityReader] = Registry(
    "mode", "static", bridge_only=True
)
# A `Continuous` static ability whose one modification Vellum says as a rule change rather
# than a change to the affected objects ("Each creature assigns combat damage equal to its
# toughness rather than its power."), keyed by that modification's type: the `Continuous`
# reader hands the whole static ability to it.
RULE_MODIFICATIONS: Registry[AbilityReader] = Registry(
    "modifications", "rule_modification", bridge_only=True
)
# A `GenericEffect` whose one `static_abilities` entry has a mode handled by another bridge
# module (`AssignNoCombatDamage`, etc.), keyed by that static ability's `mode`: the
# `GenericEffect` reader hands the effect node to it.
GENERIC_EFFECT_MODES: Registry[Reader] = Registry(
    "mode", "generic_effect", bridge_only=True
)
# A `GenericEffect` about a player rather than objects, keyed by its whole shape: the
# effect, or None to decline.
GENERIC_EFFECT_HEADS: Ordered[Callable[[Node, Build], str | None]] = Ordered(
    "effect", bridge_only=True
)
# Says whether an Oracle text means this permanent where Phase writes `SelfRef`.
SELF_SUBJECTS: Ordered[Callable[[str], bool]] = Ordered("affected", bridge_only=True)
# A `SearchLibrary` node's `filter` that is not one `Typed` node, keyed by its type.
SEARCH_FILTERS: Registry[Reader] = Registry(
    "filter", "SearchLibrary.filter", bridge_only=True
)
COSTS: Registry[CostReader] = Registry("cost")
RESTRICTIONS: Registry[RestrictionReader] = Registry(
    "activation_restrictions", "restriction", bridge_only=True
)
KEYWORDS: Registry[KeywordReader] = Registry("keywords", "keyword", bridge_only=True)
# Run after a face's keywords are all read, for keywords that Oracle prints together.
KEYWORD_FINISHERS: Ordered[KeywordFinisher] = Ordered("keywords", bridge_only=True)
# The Phase nodes that a keyword's own ability replaces, as `Build.optional_drops`,
# keyed by Phase's keyword name and given its parameter, or None for a bare keyword.
KEYWORD_EXPANSIONS: Registry[Callable[[object], list[Drop]]] = Registry(
    "keywords", "keyword_expansion", bridge_only=True
)
PRODUCED: Registry[ProducedReader] = Registry("produced", "mana_produced")
# Keyed by field name, and `casting_options:<type>` for each casting option.
CARD_FIELDS: Registry[CardFieldReader] = Registry("card", bridge_only=True)
# A `condition` type that Vellum states as an ability modifier (`.if_you_control`,
# `.at_class_level`), tried before the condition is rejected.
# The payload of a keyword Phase gives as a map, `{"Protection": ...}`, keyed by its one
# key: the `Modification` expression it grants.
GRANTED_KEYWORDS: Registry[Callable[[object, Build], str]] = Registry(
    "keyword", "AddKeyword", bridge_only=True
)
GATES: Registry[Modifier] = Registry("condition", "gate", bridge_only=True)
TRIGGER_LISTS: Ordered[TriggerList] = Ordered("triggers", bridge_only=True)
# Readers of a face's whole `static_abilities` list, as `TRIGGER_LISTS` are of `triggers`.
STATIC_LISTS: Ordered[TriggerList] = Ordered("static_abilities", bridge_only=True)
# The `controller` of a `Sacrifice` filter: the `Players` expression of who sacrifices.
SACRIFICERS: Registry[SacrificerReader] = Registry(
    "controller", "effect:Sacrifice.controller", bridge_only=True
)
TOKEN_ABILITIES: Ordered[TokenAbilityReader] = Ordered(
    "static_abilities", bridge_only=True
)


class PlayerScope(Protocol):
    """An effect that each opponent or each player follows."""

    def check(self, link: Json, following: object, text: str) -> None: ...

    def read(self, code: Node, build: Build, reader: Reader) -> str: ...


# Keyed by effect type: the effects that a `player_scope` can make other players follow.
PLAYER_SCOPES: Registry[PlayerScope] = Registry(
    "effect", "ability.player_scope", bridge_only=True
)


# Keyed by the type of a `player_scope` other than each opponent and each player: the
# `Players` expression of who it names.
SCOPE_PLAYERS: Registry[Callable[[object, Build], str]] = Registry(
    "player_scope", "ability.player_scope", bridge_only=True
)


class Listed(Protocol):
    field: str
    bridge_only: bool

    def __len__(self) -> int: ...


# A face's rules that Phase's entry does not say: its store record, its drafted abilities and
# its build, giving the abilities the face lists.
FaceFinisher = Callable[[Json, list[Ability], Build], list[Ability]]
FACE_FINISHERS: Ordered[FaceFinisher] = Ordered("card_type", bridge_only=True)


def finished_face(face: Json, abilities: list[Ability], build: Build) -> list[Ability]:
    """The abilities a face lists after every `FACE_FINISHERS` reader."""
    for finish in FACE_FINISHERS:
        abilities = finish(face, abilities, build)
    return abilities


ALL: dict[str, Listed] = {
    "TARGETS": TARGETS,
    "PROPERTIES": PROPERTIES,
    "CONTROLLERS": CONTROLLERS,
    "QUANTITIES": QUANTITIES,
    "CONDITIONS": CONDITIONS,
    "EFFECTS": EFFECTS,
    "FOLDS": FOLDS,
    "PREFIX_FOLDS": PREFIX_FOLDS,
    "TARGET_HEADS": TARGET_HEADS,
    "ABILITY_FIELDS": ABILITY_FIELDS,
    "EFFECT_CHOICES": EFFECT_CHOICES,
    "TARGET_COUNTS": TARGET_COUNTS,
    "TARGET_SETS": TARGET_SETS,
    "DURATIONS": DURATIONS,
    "PERMISSION_DURATIONS": PERMISSION_DURATIONS,
    "TRIGGERS": TRIGGERS,
    "CHAIN_SPANS": CHAIN_SPANS,
    "JOINS": JOINS,
    "LATE_CONDITIONS": LATE_CONDITIONS,
    "INTERVENING_IFS": INTERVENING_IFS,
    "CONSTRAINTS": CONSTRAINTS,
    "TRIGGER_QUALIFIERS": TRIGGER_QUALIFIERS,
    "REPLACEMENTS": REPLACEMENTS,
    "MODIFICATIONS": MODIFICATIONS,
    "MODIFICATION_FOLDS": MODIFICATION_FOLDS,
    "STATIC_MODES": STATIC_MODES,
    "CONDITIONED_STATIC_MODES": CONDITIONED_STATIC_MODES,
    "COSTS": COSTS,
    "RESTRICTIONS": RESTRICTIONS,
    "KEYWORDS": KEYWORDS,
    "KEYWORD_FINISHERS": KEYWORD_FINISHERS,
    "KEYWORD_EXPANSIONS": KEYWORD_EXPANSIONS,
    "PRODUCED": PRODUCED,
    "CARD_FIELDS": CARD_FIELDS,
    "GRANTED_KEYWORDS": GRANTED_KEYWORDS,
    "GATES": GATES,
    "TRIGGER_LISTS": TRIGGER_LISTS,
    "STATIC_LISTS": STATIC_LISTS,
    "SACRIFICERS": SACRIFICERS,
    "TOKEN_ABILITIES": TOKEN_ABILITIES,
    "PLAYER_SCOPES": PLAYER_SCOPES,
    "SCOPE_PLAYERS": SCOPE_PLAYERS,
    "GENERIC_EFFECT_HEADS": GENERIC_EFFECT_HEADS,
    "SELF_SUBJECTS": SELF_SUBJECTS,
    "FACE_FINISHERS": FACE_FINISHERS,
}

# One modification of a copy's "except" clause, keyed by its type, given its node, the build
# and all the clause's modifications: the `CopyChange` it is, or None when another of them
# says it.
CopyChangeReader = Callable[[Node, Build, list[object]], str | None]
COPY_CHANGES: Registry[CopyChangeReader] = Registry(
    "additional_modifications",
    "replacement.execute.effect.additional_modifications",
    bridge_only=True,
)
ALL["COPY_CHANGES"] = COPY_CHANGES

# An ability with modes: its raw node, and the builder of the triggered ability it is, or "".
ModalReader = Callable[[Json, Build, str], Ability]
MODAL_ABILITIES: Registry[ModalReader] = Registry(
    "modal", "ability.modal", bridge_only=True
)
