"""XMage's commands for choices made as an effect resolves."""

from __future__ import annotations

import json
from pathlib import Path
from typing import TYPE_CHECKING, cast

from . import xmage_classes
from .card_facts import Json
from .keyword_bits import CHOSEN_KEYWORDS
from .oracle_choices import chooses_color_set
from .oracle_errors import Unsupported
from .trace_answers import COLOR_COUNT, color_set
from .xmage_commander import seat_count
from .xmage_java import COLORS, java_string

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position


def choose_keyword(exporter: Exporter, who: str, bit: int) -> None:
    """XMage's `GainsChoiceOfAbilitiesEffect` offers each ability by its rules text."""
    if bit not in CHOSEN_KEYWORDS:
        raise Unsupported(f"choose-keyword value {bit} is not a keyword bit")
    exporter.emit(f"setChoice({who}, {java_string(CHOSEN_KEYWORDS[bit])});")


def counter_kind_name(kind: int) -> str:
    """The name of the counter at place `kind` of `CounterKind::ALL`, which is the catalog's
    kinds in the order of their names."""
    catalogs = Path(__file__).resolve().parents[3] / "data" / "catalogs.json"
    return sorted(json.loads(catalogs.read_text("utf-8"))["counter_kinds"])[kind]


def add_counter_kind(exporter: Exporter, who: str, kind: int) -> None:
    """XMage's `AddCounterChoiceSourceEffect` offers each kind of counter by its name,
    capitalized. `kind` is its place in Vellum's `CounterKind::ALL`."""
    name = counter_kind_name(kind)
    exporter.emit(f"setChoice({who}, {java_string(name[:1].upper() + name[1:])});")


def named_choice(
    exporter: Exporter, who: str, purpose: object, pick: Json, source: str
) -> bool:
    """Answers a choice XMage offers by name, a kind of counter, a token, a card to
    copy or a keyword. Returns whether `purpose` is one of them."""
    if purpose == "add-counter-kind":
        add_counter_kind(exporter, who, cast(int, pick["n"]))
    elif purpose == "create-token-kind":
        name = cast(str, pick["name"]).removesuffix(" Token")
        asked = xmage_classes.yes_no_tokens(source) if source else None
        if asked is not None and name in asked:
            answer = "true" if name == asked[0] else "false"
        else:
            # Other XMage token menus offer each token by its subtype.
            answer = java_string(name)
        exporter.emit(f"setChoice({who}, {answer});")
    elif purpose == "card-to-copy":
        # XMage offers each card by its name.
        exporter.emit(f"setChoice({who}, {java_string(cast(str, pick['name']))});")
    elif purpose == "choose-keyword":
        choose_keyword(exporter, who, cast(int, pick["n"]))
    else:
        return False
    return True


def choose_player(exporter: Exporter, who: str, player: object) -> None:
    """XMage's `ChoosePlayerEffect` and `ChooseOpponentEffect` choose a player that is no
    target, which its test player takes from the choice queue by name ("PlayerB")."""
    variable = exporter.player(player)
    name = variable[0].upper() + variable[1:]
    exporter.emit(f"setChoice({who}, {java_string(name)});")


def lone_opponent_after_may(
    exporter: Exporter, who: str, seat: int, resolving: str, what: str
) -> None:
    """XMage's class for "you may have an opponent gain control of it" (Vislor Turlough) asks
    which opponent after the yes, even with one, where Vellum asks nothing. With more
    opponents Vellum asks too, and that answer is exported as its own."""
    text = exporter.faces.oracle.get(resolving, "").lower()
    if what == "Yes" and "may have an opponent gain control of" in text:
        if seat_count(exporter.setup) == 2:
            name = exporter.opponent(seat)
            name = name[0].upper() + name[1:]
            exporter.emit(f"setChoice({who}, {java_string(name)});")


def combination(
    exporter: Exporter,
    who: str,
    p: Position,
    source: str,
    offered: list[int],
    color: int,
) -> None:
    """Count all the picks and answer with the amounts XMage asks for."""
    exporter.mana_distribution.append(color)
    if p.mana_choices_remaining == 1:
        if (
            len(offered) == 2
            and source
            and (asked := xmage_classes.mana_amount_with_remainder(source))
            and asked in (COLORS[n] for n in offered)
        ):
            offered = [COLORS.index(asked)]
        amounts = ", ".join(str(exporter.mana_distribution.count(n)) for n in offered)
        exporter.emit(f"setChoiceAmount({who}, {amounts});")
        exporter.mana_distribution.clear()


def xmage_color_set(
    exporter: Exporter, who: str, action: Json, p: Position, source: str
) -> bool:
    """Queue a named color, then the yes-or-no prompts XMage asks between picks."""
    if (
        action.get("purpose", p.purpose) != "color"
        or action["kind"] != "ChooseObject"
        or not chooses_color_set(exporter.faces.oracle, source)
    ):
        return False
    following: list[Json] = []
    for later, position in zip(
        exporter.actions[exporter.index + 1 :], exporter.trace[exporter.index + 1 :]
    ):
        if position.purpose != "color" or position.kind != "ChooseUpTo":
            break
        if later["action"] == "Assert":
            continue
        if later["action"] != "Answer" or later["player"] != action["player"]:
            break
        following.append(later)
    colors, used = color_set(
        cast(Json, answer["pick"]) for answer in (action, *following)
    )
    exporter.taken.update(id(answer) for answer in following[: used - 1])
    for index, color in enumerate(colors):
        if index:
            exporter.emit(f"setChoice({who}, true);")
        exporter.emit(f"setChoice({who}, {java_string(COLORS[color])});")
    if len(colors) < COLOR_COUNT:
        exporter.emit(f"setChoice({who}, false);")
    return True


def color_choice(
    exporter: Exporter, who: str, p: Position, resolving: str, color: int
) -> None:
    """Answers one pick of a color or of the color of one mana."""
    if p.purpose == "mana-color" and p.mana_choices_remaining in (None, 1):
        asked = xmage_classes.yes_no_colors(resolving) if resolving else None
        if asked is not None and COLORS[color] in asked:
            yes = "true" if COLORS[color] == asked[0] else "false"
            exporter.emit(f"setChoice({who}, {yes});")
            return
    offered = exporter.cards.combination_colors(resolving)
    if p.mana_choices_remaining is None:
        if p.purpose == "mana-color":
            exporter.emit(f"setManaColorChoice({who}, {color});")
        else:
            # XMage names an ordinary color choice; Vellum numbers it as CR 105.1 does.
            exporter.emit(f"setChoice({who}, {java_string(COLORS[color])});")
    elif (
        not offered and p.mana_choices_remaining == 1 and not exporter.mana_distribution
    ):
        exporter.emit(f"setManaColorChoice({who}, {color});")
    else:
        combination(
            exporter, who, p, resolving, offered or list(range(len(COLORS))), color
        )


def top_or_bottom_answered(
    exporter: Exporter,
    who: str,
    kind: str,
    what: str,
    p: Position,
    purpose: object,
    resolving: str,
) -> bool:
    """Answers a top-or-bottom choice that XMage doesn't ask as a plain yes for the top: a
    clash's, and a card whose class asks about the bottom. Returns whether it did. Every answer
    passes here, so that `exporter.clashing` says whether the last one was a clash's."""
    # Only a clash's top-or-bottom choice goes through XMage's `ClashEffect`. Another card's,
    # such as Subtlety's "its owner puts it on the top or bottom of their library", is a plain
    # yes or no, answered with no opponent chosen first.
    clash = (
        purpose == "top-or-bottom"
        and "clash" in exporter.faces.oracle.get(resolving, "").lower()
    )
    clashing, exporter.clashing = exporter.clashing, clash
    if kind != "YesNo" or purpose != "top-or-bottom":
        return False
    if clash:
        chooses = (
            "clash with defending player"
            not in exporter.faces.oracle.get(resolving, "").lower()
        )
        if chooses and not clashing and p.stack:
            # XMage's `ClashEffect` first has the controller choose an opponent, by name,
            # from the choice queue, though it has only one. `ClashTargetEffect`, which
            # clashes with a player already named, asks nobody.
            variable = exporter.opponent(cast(int, p.stack[-1]["controller"]))
            name = variable[0].upper() + variable[1:]
            exporter.emit(
                f"setChoice({exporter.player(p.stack[-1]['controller'])}, {java_string(name)});"
            )
        # A clash: XMage asks each clashing player "Put the card back on top of your library?"
        # in turn order, a yes for the top as Vellum's prompt is.
        yes = what == "Yes"
    elif xmage_classes.asks_to_bottom(resolving):
        yes = what != "Yes"
    else:
        return False
    exporter.emit(f"setChoice({who}, {'true' if yes else 'false'});")
    return True
