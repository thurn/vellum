"""Later sentences about the card just looked at, revealed or chosen.

- "Look at the top card of your library. If it's a [type] card, you may [put it somewhere].
  If you don't, [something else with it]", and the same without the second sentence.
- "Look at the top card of [a] library. You may exile it, or put it into the graveyard".
- "Reveal the top card. If it's a creature card, put it onto the battlefield, otherwise you
  may put it on the bottom", or gain and lose life for its toughness and power.
- "Look at the top five cards of target player's library. You may then have that player
  shuffle."
- "Each opponent chooses a creature card in their graveyard", and a card chosen at random
  in your graveyard.

A shape is read only when the whole Oracle sentence and the whole Phase tree are the ones
listed, so no other wording can be taken for it.
"""

from __future__ import annotations

import re
from typing import cast

from ..build import Build, Target
from ..compose import ability
from ..node import Json, Node, Unsupported
from ..registry import PREFIX_FOLDS
from ..targets import card_filter_of, filter_of, target
from . import b7_effects_reveals_dice as b7

TOP = "top_of_library(&you(), 1)"
# Fields of a link that say how Phase came by it, not what it does.
ENVELOPE = ("description", "sub_link", "printed_clause", "forward_result")


def reject(kind: str) -> Unsupported:
    return Unsupported(f"{kind}: unsupported shape or wording", kind)


def bare(value: object) -> object:
    """A Phase tree without the fields that say nothing, spelled one way. Phase leaves
    out whose library yours is, and one card to put away, and writes "if you don't" as
    either of two tags."""
    if isinstance(value, dict):
        node = cast(Json, value)
        if node.get("type") == "IfYouDo":
            return {"type": "EffectOutcome", "signal": "OptionalEffectPerformed"}
        fields = {
            key: bare(each)
            for key, each in node.items()
            if not (
                each is None
                or each is False
                or each == []
                or key in ENVELOPE
                or key == "target_choice_timing"
                or (key == "kind" and each in ("Spell", "Activated"))
                or (key == "player" and each == {"type": "Controller"})
            )
        }
        if node.get("type") == "PutAtLibraryPosition":
            if fields.get("count") == {"type": "Fixed", "value": 1}:
                del fields["count"]
        return fields
    if isinstance(value, list):
        return [bare(each) for each in cast(list[object], value)]
    return value


def kind(name: str, **fields: object) -> Json:
    return {"type": name, **fields}


def link(effect: Json, **fields: object) -> Json:
    return cast(Json, bare({"effect": effect, **fields}))


PARENT: Json = kind("ParentTarget")
LOOK: Json = kind(
    "Dig",
    count=kind("Fixed", value=1),
    keep_count=0,
    filter=kind("Any"),
)
REVEAL: Json = kind("RevealTop", count=1)
NOT_DONE: Json = kind(
    "Not", condition=kind("EffectOutcome", signal="OptionalEffectPerformed")
)


def move(to: str, **extra: object) -> Json:
    return kind("ChangeZone", destination=to, target=PARENT, **extra)


BOTTOM: Json = kind("PutAtLibraryPosition", target=PARENT, position=kind("Bottom"))


def types(*names: str) -> str:
    joined = f"Types::{names[0].upper()}"
    for name in names[1:]:
        joined += f".union(Types::{name.upper()})"
    return f"Filter::Types({joined})"


def revealed(*names: str) -> Json:
    return kind("RevealedHasCardType", card_types=list(names))


def onto(objects: str, tapped: bool = False, under: str = "None") -> str:
    return (
        f"put_onto_battlefield(&PutOnto {{ objects: {objects}, under: {under}, "
        f"tapped: {str(tapped).lower()}, linked: false, attacking: None, "
        "counters: &[], changed: &[], attacking_if: None, counters_if: None })"
    )


def may(effect: str) -> str:
    return f"may(you(), &{effect})"


def sequence(*effects: str) -> str:
    return f"sequence(&[{', '.join(effects)}])"


def if_not_done(effect: str) -> str:
    return f"if_then(Condition::Not(&Condition::Did), &{effect})"


def otherwise(card: str, first: str, second: str) -> str:
    """ "If it's a [card], you may [first]. If you don't, [second]"."""
    matches = f"Condition::Is({TOP}, {card})"
    return f"if_else({matches}, &{sequence(first, if_not_done(second))}, &{second})"


def only_if(card: str, effect: str) -> str:
    return f"if_then(Condition::Is({TOP}, {card}), &{effect})"


def tree(body: Node, child: object) -> tuple[Json, object]:
    return cast(Json, bare(body.fields)), bare(child)


def looked_types(build: Build, text: str, effect: Json, child: object) -> str | None:
    """A look or reveal of your top card, and what its type lets you do with it."""
    head = cast(Json, child) if isinstance(child, dict) else {}
    hand = f"return_to_hand({TOP})"
    shown = sequence(f"reveal({TOP})", hand)
    bottom = f"put_into_library({TOP}, LibraryPosition::Bottom)"
    grave = f"put_into_graveyard({TOP})"
    if effect == LOOK:
        for names, words in (
            (("Creature", "Planeswalker"), "creature or planeswalker"),
            (("Land",), "land"),
        ):
            for place, again, then in (
                (bottom, BOTTOM, "put it on the bottom of your library"),
                (grave, move("Graveyard"), "put it into your graveyard"),
            ):
                said = (
                    f"look at the top card of your library. if it's a {words} card, you "
                    "may reveal it and put it into your hand. if you don't put the card "
                    f"into your hand, you may {then}."
                )
                expected = link(
                    REVEAL,
                    sub_ability=link(
                        move("Hand"),
                        sub_ability=link(again, condition=NOT_DONE, optional=True),
                    ),
                    condition=revealed(*names),
                    optional=True,
                )
                if text == said and head == expected:
                    return otherwise(types(*names), may(shown), may(place))
        said = (
            "look at the top card of your library. if it's a land card, you may put it "
            "onto the battlefield tapped. if you don't put the card onto the "
            "battlefield, you may put it on the bottom of your library."
        )
        expected = link(
            move("Battlefield", enter_tapped=True),
            sub_ability=link(BOTTOM, condition=NOT_DONE, optional=True),
            condition=revealed("Land"),
            optional=True,
        )
        if text == said and head == expected:
            return otherwise(types("Land"), may(onto(TOP, True)), may(bottom))
        said = (
            "look at the top card of your library. if it's a permanent card, you may put "
            "it onto the battlefield. if you don't put it onto the battlefield, put it "
            "into your hand."
        )
        expected = link(
            move("Battlefield"),
            sub_ability=link(move("Hand"), condition=NOT_DONE),
            condition=kind(
                "TargetMatchesFilter",
                filter=kind("Typed", type_filters=["Permanent"]),
            ),
            optional=True,
        )
        if text == said and head == expected:
            permanent = card_filter_of(
                Node({"type_filters": ["Permanent"]}, "target"), build
            )
            return otherwise(permanent, may(onto(TOP)), hand)
        chosen = kind(
            "Typed",
            type_filters=["Creature"],
            properties=[kind("IsChosenCreatureType")],
        )
        said = (
            "look at the top card of your library. if it's a creature card of the chosen "
            "type, you may reveal it and put it into your hand."
        )
        expected = link(
            REVEAL,
            sub_ability=link(move("Hand")),
            condition=kind(
                "RevealedHasCardType",
                card_types=["Creature"],
                additional_filter=kind("IsChosenCreatureType"),
            ),
            optional=True,
        )
        if text == said and head == expected:
            card = filter_of(Node(chosen, "target"), build)
            return only_if(card, may(shown))
    if effect == REVEAL:
        said = (
            "reveal the top card of your library. if it's a creature card, you may put "
            "it onto the battlefield. otherwise, you may put that card on the bottom of "
            "your library."
        )
        said_must = said.replace(
            "you may put it onto the battlefield", "put it onto the battlefield"
        )
        expected = link(
            move("Battlefield"),
            else_ability=link(BOTTOM, optional=True),
            condition=revealed("Creature"),
        )
        if text == said_must and head == expected:
            matches = f"Condition::Is({TOP}, {types('Creature')})"
            return f"if_else({matches}, &{onto(TOP)}, &{may(bottom)})"
        said = (
            "reveal the top card of your library. if it's a creature card, you gain life "
            "equal to that card's toughness, lose life equal to its power, then put it "
            "into your hand."
        )
        value = lambda name, scope: kind("Ref", qty=kind(name, scope=kind(scope)))
        creature = revealed("Creature")
        expected = link(
            kind("GainLife", amount=value("Toughness", "Demonstrative")),
            sub_ability=link(
                kind("LoseLife", amount=value("Power", "Anaphoric")),
                sub_ability=link(move("Hand"), condition=creature),
                condition=creature,
            ),
            condition=creature,
        )
        if text == said and head == expected:
            life = (
                f"Effect::GainLife {{ player: you(), amount: Amount::Toughness({TOP}) }}",
                f"Effect::LoseLife {{ player: you(), amount: Amount::Power({TOP}) }}",
                hand,
            )
            matches = f"Condition::Is({TOP}, {types('Creature')})"
            return sequence(f"reveal({TOP})", f"if_then({matches}, &{sequence(*life)})")
    return None


def made_instead(
    body: Node, duration: object, child: object, build: Build, text: str
) -> str | None:
    """A land onto the battlefield tapped, or else a token."""
    said = (
        "look at the top card of your library. if it's a land card, you may put it onto "
        "the battlefield tapped. if you didn't put a card onto the battlefield this "
        "way, create "
    )
    if not text.startswith(said) or bare(body.fields) != LOOK:
        return None
    first = cast(Json, child) if isinstance(child, dict) else {}
    token = first.get("sub_ability")
    stripped = dict(cast(Json, bare(first)))
    stripped.pop("sub_ability", None)
    if stripped != link(
        move("Battlefield", enter_tapped=True),
        condition=revealed("Land"),
        optional=True,
    ) or not isinstance(token, dict):
        return None
    made = dict(cast(Json, token))
    condition = made.pop("condition", None)
    inner = cast(Json, made.get("effect"))
    if bare(condition) != NOT_DONE or inner.get("type") != "Token" or duration:
        raise reject("sub_ability.effect:ParentTarget")
    words = build.description[build.description.lower().index("this way, create ") :]
    build.description = words.removeprefix("this way, ")
    create = ability(made, build, parent=True)
    if len(create.effects) != 1:
        raise reject("sub_ability.effect:ParentTarget")
    matches = f"Condition::Is({TOP}, {types('Land')})"
    token_effect = create.effects[0]
    taken = sequence(may(onto(TOP, True)), if_not_done(token_effect))
    return f"if_else({matches}, &{taken}, &{token_effect})"


def of_a_player(effect: Json, count: int, build: Build) -> Target | None:
    """The target player whose top `count` cards are looked at."""
    player = effect.get("player")
    if effect != {**LOOK, "player": player, "count": kind("Fixed", value=count)}:
        return None
    if player not in (kind("Player"), kind("Typed", controller="Opponent")):
        return None
    return target(player, build)


def player_library(build: Build, text: str, effect: Json, child: object) -> str | None:
    """What may be done with the cards of a library after looking."""
    head = cast(Json, child) if isinstance(child, dict) else {}
    if text == ("look at the top card of your library. you may exile that card.") and (
        effect,
        head,
    ) == (LOOK, link(move("Exile"), optional=True)):
        return may(f"exile({TOP})")
    if text == (
        "look at the top card of target player's library. you may put that card into "
        "that player's graveyard."
    ) and head == link(move("Graveyard"), optional=True):
        subject = of_a_player(effect, 1, build)
        if subject is None:
            return None
        build.add_target(subject.spec)
        card = f"top_of_library(&{subject.players}, 1)"
        return sequence(f"look_at(you(), {card})", may(f"put_into_graveyard({card})"))
    if text == (
        "look at the top five cards of target player's library. you may then have that "
        "player shuffle that library."
    ) and head == link(kind("Shuffle", target=PARENT), optional=True):
        subject = of_a_player(effect, 5, build)
        if subject is None:
            return None
        build.add_target(subject.spec)
        cards = f"top_of_library(&{subject.players}, 5)"
        return sequence(f"look_at(you(), {cards})", may(f"shuffle({subject.players})"))
    return None


def chosen_card(build: Build, text: str, effect: Json, child: object) -> str | None:
    """A card chosen in a graveyard, and what is done with it."""
    creature = kind("Typed", type_filters=["Creature"])
    if text == (
        "each opponent chooses a creature card in their graveyard. put those cards onto "
        "the battlefield under your control."
    ):
        each = {"Each": "Opponents"}
        expected = kind(
            "ChooseFromZone",
            count=1,
            zone="Graveyard",
            zone_owner=each,
            filter=creature,
            chooser=each,
            candidate_source="Direct",
        )
        returned = kind(
            "ChangeZoneAll",
            origin="Graveyard",
            destination="Battlefield",
            target=kind("TrackedSet", id=0),
            enters_under="You",
        )
        if effect != expected or child != link(returned):
            return None
        pick = (
            "choose(that_player(), cards_in(Zone::Graveyard, &Players::ThatPlayer, "
            "creature()), Prompt::new(Purpose::Choose).most(1))"
        )
        return sequence(
            f"for_each_player(each_opponent(), &{pick})",
            onto("those()", under="Some(you())"),
        )
    if text == (
        "choose a card at random in your graveyard. if it's a creature card, put it "
        "onto the battlefield. otherwise, put it into your hand."
    ):
        expected = kind(
            "ChooseFromZone",
            count=1,
            zone="Graveyard",
            zone_owner="Controller",
            filter=kind("Typed", type_filters=["Card"]),
            chooser="Controller",
            candidate_source="Direct",
            random=True,
        )
        then = link(
            move("Battlefield"),
            else_ability=link(move("Hand")),
            condition=kind("TargetMatchesFilter", filter=creature, use_lki=True),
        )
        if effect != expected or child != then:
            return None
        cards = "cards_in(Zone::Graveyard, &you(), Filter::Any)"
        matches = f"Condition::Is(those(), {types('Creature')})"
        return sequence(
            f"choose_at_random({cards})",
            f"if_else({matches}, &{onto('those()')}, &return_to_hand(those()))",
        )
    return None


def later_sentence(
    body: Node, duration: object, child: object, build: Build, parent: bool
) -> tuple[str, object] | None:
    said = b7.description(build)
    starts = (
        "look at the top ",
        "reveal the top ",
        "each opponent chooses ",
        "choose a card at random ",
    )
    lower = said.lower()
    at = min((lower.find(s) for s in starts if s in lower), default=-1)
    if at < 0 or parent or duration is not None:
        return None
    text = lower[at:]
    effect, rest = tree(body, child)
    for found in (
        looked_types(build, text, effect, rest),
        player_library(build, text, effect, rest),
        chosen_card(build, text, effect, rest),
    ):
        if found is not None:
            return found, None
    made = made_instead(body, duration, child, build, text)
    return None if made is None else (made, None)


PREFIX_FOLDS.readers.insert(0, later_sentence)
