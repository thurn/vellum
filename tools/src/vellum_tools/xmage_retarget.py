"""The XMage commands for a spell or ability whose target an effect changes (CR 115.7):
the new target of one that must change, and the old target where no other was legal."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from . import xmage_classes
from .card_facts import Json, Unsupported
from .xmage_java import java_string
from .xmage_trace import Position, cast_targets

if TYPE_CHECKING:
    from .xmage import Exporter


# What `VellumScenarioTest` reads a pick of a spell or ability on the stack by.
STACK_ENTRY = "vellum:stack-entry:"


def target_command(who: str, pick: Json, p: Position, exporter: Exporter) -> str:
    """The `addTarget` that names `pick`, a card or a player."""
    if pick["pick"] == "Player":
        return f"addTarget({who}, {exporter.player(cast(int, pick['player']))});"
    if pick["pick"] != "Card":
        raise Unsupported(f"a new target {pick['pick']} XMage has no name for")
    return f"addTarget({who}, {java_string(p.object_name(cast(str, pick['card'])))});"


def ability_target(
    exporter: Exporter, p: Position, source: str | None, card: str
) -> str:
    """How XMage's test player names `card`, the target of the ability of `source` on the stack.
    Where that ability targets an ability ("copy target activated or triggered ability you
    control"), it names the ability of `card` by its source and its name's prefix, which
    `VellumTestPlayer` matches; otherwise it names the object. So does a spell with several such
    targets ("counter up to four target spells and/or abilities"), whose single one would go in
    the cast command (`Cards.targets_abilities`)."""
    kinds = {
        cast(str, target["kind"])
        for ability in (exporter.cards.abilities(source) if source is not None else [])
        for target in cast(list[Json], ability.get("targets", []))
        if ability["kind"] != "Spell" or cast(int, target["count"]) > 1
    }
    if not any(kind.endswith("Ability") for kind in kinds):
        return p.object_name(card)
    # A card's own spell is still on the stack under its "when you cast this spell" ability.
    # Only an instruction that could also target the spell may mean the spell.
    if "SpellOrAbility" in kinds and any(
        i["spell"] and i["name"] == card for i in p.stack
    ):
        return p.object_name(card)
    abilities = sum(1 for i in p.stack if not i["spell"] and i["name"] == card)
    if not abilities:
        return p.object_name(card)  # A permanent, for another instance of "target".
    if card == source or abilities > 1:
        raise Unsupported(
            "a target among several abilities on the stack from one source"
        )
    return f"{card}\tstack ability ("


def offers_itself(
    exporter: Exporter, action: Json, p: Position, source: str | None
) -> bool:
    """Whether XMage, after `action` picks the last other spell or ability, still offers the
    spell of `source` being cast: `TargetStackObject` lists every object on the stack, so "up to
    four target spells and/or abilities" goes on asking."""
    card = cast(Json, action["pick"]).get("card")
    return any(i["name"] == card for i in p.stack[:-1]) and any(
        target["kind"] == "SpellOrAbility" and cast(int, target["count"]) > 1
        for ability in exporter.cards.abilities(source or "")
        if ability["kind"] == "Spell"
        for target in cast(list[Json], ability.get("targets", []))
    )


def retargets(
    exporter: Exporter, action: Json, p: Position, source: str, who: str
) -> bool:
    """Queues the new target of a spell whose target `source`, resolving, must change
    ("change the target of", a `ChangeTargets` instruction of `ChangeTheTarget`), and says whether it did. XMage's
    `ChooseNewTargetsTargetEffect` with its change forced asks for the new target alone,
    with no question whether to change it. Spellskite's effect asks of each target of the
    spell in turn, and asks again until one is a yes."""
    if action.get("purpose", p.purpose) != "change-target":
        return False
    if xmage_classes.uses(source, '"Change target from "'):
        exporter.lines.extend(changed_in_turn(exporter, action, p, who))
        return True
    if not exporter.changers:
        return False
    changer, _ = exporter.changers.pop()
    pick = cast(Json, action["pick"])
    if to_a_player(exporter, changer):
        # Rebound's effect asks with `choose`, which reads the choices.
        variable = exporter.player(cast(int, pick["player"]))
        name = java_string(variable[0].upper() + variable[1:])
        exporter.emit(f"setChoice({who}, {name});")
    else:
        exporter.emit(target_command(who, pick, p, exporter))
    return True


def changed_in_turn(
    exporter: Exporter, action: Json, p: Position, who: str
) -> list[str]:
    """A no for each target chosen before the one that changes, and a yes for that one. The
    spell is the one below the resolving ability on the stack."""
    spell = p.stack[-2]["name"] if len(p.stack) > 1 else None
    chosen = [
        cast(Json, answer["pick"])
        for answer, at in zip(exporter.actions, exporter.trace[: exporter.index])
        if answer.get("kind") == "Target"
        and at.purpose == "target"
        and at.stack
        and at.stack[-1]["name"] == spell
    ]
    changed = cast(Json, action["pick"])
    if chosen.count(changed) != 1:
        raise Unsupported("a target change whose old target the trace does not show")
    before = [f"setChoice({who}, false);"] * chosen.index(changed)
    return [*before, f"setChoice({who}, true);"]


def picks_entry(
    exporter: Exporter, action: Json, p: Position, source: str | None, who: str
) -> bool:
    """Queues a pick of a spell or ability on the stack that `source`, resolving, lets its
    controller choose new targets for (a `RetargetAnyOthers` instruction), and says whether
    `action` is one. XMage asks for all of them at once and offers the resolving ability too, so
    its test player takes the picks queued with this prefix (`chooseStackEntries`). An end after a
    pick needs none, since the answers for the new targets follow."""
    if (
        action["kind"] != "ChooseUpTo"
        or action.get("purpose", p.purpose) != "choose"
        or exporter.cards.instruction(source or "", "RetargetAnyOthers") is None
    ):
        return False
    prefix = f'setChoice({who}, "{STACK_ENTRY}'
    card = cast(Json, action["pick"]).get("card")
    if card is not None:
        exporter.emit(f"setChoice({who}, {java_string(f'{STACK_ENTRY}{card}')});")
    elif not (exporter.lines and exporter.lines[-1].startswith(prefix)):
        exporter.emit(f"setChoice({who}, {java_string(STACK_ENTRY)});")
    return True


def unchanged_targets(exporter: Exporter, p: Position) -> None:
    """For each spell that must change a target ("change the target of") and left the stack
    without Vellum asking for the new one, because no other target was legal (CR 115.7a), the
    old target, which XMage asks for and then keeps."""
    names = [cast(str, item["name"]) for item in p.stack if item["spell"]]
    for changer, who in list(exporter.changers):
        if changer in names:
            continue
        exporter.changers.remove((changer, who))
        changed = exporter.targeted.get(changer)
        old = (
            exporter.targeted.get(cast(str, changed["card"]))
            if changed is not None and changed["pick"] == "Card"
            else None
        )
        if old is None:
            raise Unsupported(
                "a target change whose old target the trace does not show"
            )
        exporter.emit(target_command(who, old, p, exporter))


def to_a_player(exporter: Exporter, card: str) -> bool:
    """Whether the new target `card` gives must be a player."""
    instruction = exporter.cards.instruction(card, "ChangeTargets")
    return (instruction or {}).get("change") == "ChangeTheTargetToPlayer"


def cast_changer(exporter: Exporter, card: str, who: str) -> None:
    """Notes `card`, cast by `who`, if it must change the target of the spell it targets
    (a `ChangeTargets` instruction of `ChangeTheTarget`), with that spell, for `retargets` and `unchanged_targets`.
    """
    instruction = exporter.cards.instruction(card, "ChangeTargets")
    if instruction is None or instruction.get("change") not in (
        "ChangeTheTarget",
        "ChangeTheTargetToPlayer",
    ):
        return
    answers = cast_targets(exporter.actions, exporter.trace, exporter.index)
    if answers:
        exporter.targeted[card] = cast(Json, answers[0].answer["pick"])
    exporter.changers.append((card, who))


def target_controller(exporter: Exporter, seat: object, card: str) -> str:
    """The controller of the spell that `card`, cast at hand by `seat`, targets."""
    names = {
        cast(Json, target.answer["pick"]).get("card")
        for target in cast_targets(exporter.actions, exporter.trace, exporter.index)
        if target.answer["player"] == seat and target.answer["kind"] == "Target"
    }
    for item in exporter.trace[exporter.index].stack:
        if item["name"] in names:
            return exporter.player(item["controller"])
    raise Unsupported(f"{card} without a target spell on the stack")
