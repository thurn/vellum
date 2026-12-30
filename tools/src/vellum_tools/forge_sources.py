"""The sources of mana that Vellum tapped for a cast or activation, as the Forge harness taps them."""

from __future__ import annotations

from collections.abc import Sequence
from typing import cast

from . import forge_assist
from .card_facts import Cards, SYMBOLS
from .mana_symbols import SELF_REFERENCE, has_variable_mana_tap, made_for_taps, tap_text
from .payment_mana import made_by
from .forge_taps import (
    adds_all,
    chosen_color_tap,
    each_color_tap,
    exiles_itself_for_mana,
    life_tap,
    makes_one_of_several,
    priced_tap_selector,
    recorded_tap,
    sacrificed_for_colors,
)
from .payment_trace import paying_position

JsonObject = dict[str, object]


def taps(
    action: JsonObject,
    actions: Sequence[JsonObject],
    trace: Sequence[JsonObject],
    index: int,
    cards: Cards,
    lands: set[str],
    *,
    priced_activation: bool = False,
) -> list[str | JsonObject]:
    """The mana sources Vellum tapped to pay for the cast or activation `action`, at
    `actions[index]`, which the harness taps for mana before Forge's AI pays the rest.
    Scripted taps include recognized abilities with a mana cost and their prerequisites
    in trace order. A land can gain a tap ability from a basic land type.

    A source of restricted mana, as Cavern of Souls, is an object `{"card", "color",
    "restricted"}` with the mana the trace records it made, so that the harness activates
    the same one of its mana abilities for the same color: Forge spends the restricted mana
    only on what its restriction allows, and that spell gets its rider. A card whose mana a
    priced tap spent from its owner's hand is `{"card", "hand": true}`, first.
    """
    paying = paying_position(actions, trace, index)
    if paying is None:
        return []
    at, position = paying
    found = payment(action, actions, trace, index, own_mana_tap=priced_activation)
    mana = cast(list[JsonObject], position.get("mana", []))
    recorded_prices = {
        price["tap"]: price["spent"]
        for price in cast(list[JsonObject], position.get("tap_payments", []))
    }
    produced_taps = {m["tap"] for m in mana if "tap" in m}
    # Cost substitutions also tap permanents, but they must remain untapped until
    # Forge asks for convoke or improvise. This includes mana-producing creatures and
    # artifacts: remove one occurrence per pick, leaving any identical mana source.
    answers = cast(list[JsonObject], trace[at].get("forced", []))[:]
    if at > index + 1:
        answers.append({**actions[at - 1], "purpose": trace[at - 1].get("purpose")})
    for answer in answers:
        if answer.get("purpose") not in ("convoke", "improvise"):
            continue
        pick = cast(JsonObject, answer.get("pick", {}))
        name = pick.get("card")
        matching = [tap for tap in found if tap[1] == name]
        if matching:
            found.remove(
                next(
                    (tap for tap in matching if tap[0] not in produced_taps),
                    matching[0],
                )
            )
    land_types_change = cards.change_land_types()
    if produced_taps:
        production = [[m for m in mana if m.get("tap") == tap] for tap, _ in found]
    else:
        production = made_for_taps([name for _, name in found], mana)
    payments = []
    for (tap, name), made in zip(found, production, strict=True):
        paid = tap in recorded_prices
        # A land can add mana with a rider, then trigger an ability that adds another
        # unit of the same color without the rider. Only the first ability costs mana.
        remembering = [m for m in made if m["restricted"]]
        product = (
            remembering
            if paid and len({m["color"] for m in made}) == 1 and remembering
            else made
        )
        selector = priced_tap_selector(cards, name, product, paid=paid)
        payments.append((tap, name, made, selector, product))
    ordered = priced_activation or any(selector for _, _, _, selector, _ in payments)
    # A priced mana ability may spend mana a card made from its owner's hand, as Simian Spirit
    # Guide's {R} pays Azorius Signet's {1}. That mana has no tap: activate the card first, so
    # that the pool holds the mana the recorded price spends.
    tapped: list[str | JsonObject] = [
        {"card": m["source"], "hand": True}
        for m in mana
        if recorded_prices and "tap" not in m and exiles_itself_for_mana(cards, m)
    ]
    for tap_index, name, produced, selector, product in payments:
        if (
            selector is not None
            and land_types_change
            and name in lands
            and tap_index not in recorded_prices
            and not selector.startswith(("{T}", "{Q}"))
        ):
            # A priced mana ability records the mana spent on its price, so a land with no
            # recorded price made its mana another way: through the basic land type an effect
            # gave it (CR 305.6). Under Yavimaya, Talon Gates of Madara's {G} matched its
            # "{1}, {T}: Add one mana of any color", and replaying that spent mana Forge
            # needed for the spell.
            selector = None
        if (
            selector is not None
            and tap_index not in recorded_prices
            and selector.startswith("{")
            and not selector.startswith(("{T}", "{Q}"))
            and len(produced) == 1
            and cards.made_text(name, produced[0]) is not None
        ):
            # The trace records what every priced tap spent, so without a price the land made
            # the mana with its free ability. Crypt of Agadeem's "{T}: Add {B}" makes the same
            # {B} as its "{2}, {T}" with one black creature card in the graveyard.
            selector = None
        if tap := chosen_color_tap(
            cards, name, produced, priced=tap_index in recorded_prices
        ):
            if tap_index in recorded_prices:
                tap["spent"] = recorded_prices[tap_index]
            tapped.append(tap)
            continue
        if selector is not None:
            colors = " ".join(
                SYMBOLS[cast(str, m["color"])].strip("{}")
                for m in product
                for _ in range(cast(int, m.get("amount", 1)))
            )
            replay: JsonObject = {
                "card": name,
                "ability": SELF_REFERENCE.sub(lambda _: f" {name}", selector),
                "colors": colors,
            }
            if tap_index in recorded_prices:
                replay["spent"] = recorded_prices[tap_index]
            tapped.append(replay)
            continue
        if tap := sacrificed_for_colors(cards, name, produced):
            tapped.append(tap)
            continue
        if tap := each_color_tap(cards, name, produced):
            tapped.append(tap)
            continue
        if cards.restricted_mana(name):
            # Tells apart two restricted abilities of one color, as Steelswarm
            # Operator's {U} and {U}{U}. Counted before `made_by` takes an entry.
            units = sum(cast(int, m.get("amount", 1)) for m in produced)
            made = made_by(name, produced)
            color = SYMBOLS[cast(str, made["color"])].strip("{}")
            tapped.append(
                {
                    "card": name,
                    "color": color,
                    "restricted": made["restricted"],
                    "units": units,
                }
            )
        elif (
            ordered
            or cards.mana_choice(name)
            # A source of one mana of any color makes the color Vellum recorded. Left to
            # Forge's harness it makes the first color the cost still needs, which can be one
            # that another source in the payment also makes, so that Forge's AI taps a further
            # source for the color left unmade and leaves mana floating. A land that offers
            # a choice of two or three colors, such as Mystic Monastery, is the same.
            or any(
                (text := cards.made_text(name, m)) is not None
                and (text.endswith("of any color") or cards.mana_text(name) is None)
                for m in produced
            )
        ) and (
            tap := recorded_tap(
                cards, name, produced, gains_types=land_types_change and name in lands
            )
        ):
            tapped.append(tap)
        elif tap := life_tap(cards, name, produced):
            # Leaving this tap to Forge may let it pay with another land and keep its life.
            tapped.append(tap)
        elif name in lands and cards.replaced_mana_source_text(name) is not None:
            tapped.append({"card": name, "printed_tap": True})
        elif (
            len(produced) == 1
            and name not in cards.modal_back
            and has_variable_mana_tap(cards.abilities(name))
        ):
            # The trace gives the color for a tap whose product depends on the game state.
            # If the tap is omitted, Forge may use a different source to finish paying.
            made = produced[0]
            color = SYMBOLS[cast(str, made["color"])].strip("{}")
            tapped.append(
                {"card": name, "color": color, "restricted": made["restricted"]}
            )
        elif len(produced) == 1 and makes_one_of_several(cards, name, produced[0]):
            # Several mana of one chosen color, as Gilded Lotus's: only the trace says which.
            made = produced[0]
            color = SYMBOLS[cast(str, made["color"])].strip("{}")
            tapped.append(
                {"card": name, "color": color, "restricted": made["restricted"]}
            )
        elif (
            # Multiversal Passage has no mana ability but that of the type chosen for it.
            name in lands
            and (
                land_types_change
                or not cards.taps_for_one_mana(name)
                and all(a["kind"] != "Mana" for a in cards.abilities(name))
            )
            and produced
            and (made_color := produced[0]["color"]) != "Colorless"
            and all(
                m["color"] == made_color
                and m.get("amount", 1) == 1
                and not m["restricted"]
                for m in produced
            )
            and cards.made_text(name, produced[0]) is None
        ):
            # A land can tap for the mana of a gained basic land type (CR 305.6).
            # Name the color even when a triggered mana ability adds another of it.
            color = SYMBOLS[cast(str, made_color)].strip("{}")
            tapped.append({"card": name, "color": color, "restricted": False})
        elif (tap := recorded_tap(cards, name, produced)) and tap.get("sacrifice"):
            # Left to Forge, the payment can sacrifice another land for the color.
            tapped.append(tap)
        elif (
            ordered
            and len(produced) == 1
            and cast(int, produced[0].get("amount", 1)) > 1
            and not produced[0]["restricted"]
            and (symbol := SYMBOLS[cast(str, produced[0]["color"])])
            and any(
                ability["kind"] == "Mana"
                and tap_text(ability) == f"{{T}}: Add {symbol}"
                for ability in cards.abilities(name)
            )
        ):
            # A mana trigger can double the output of a printed tap. Replay that tap
            # before a priced ability tries to spend the mana it produced.
            tapped.append(
                {"card": name, "color": symbol.strip("{}"), "restricted": False}
            )
        elif (
            cards.taps_for_one_mana(name)
            or any(adds_all(text, produced) for text in cards.paragraphs(name))
            # Replay a single fixed-output tap when the trace confirms what it made.
            # Forge can float extra mana if its AI chooses a different set of sources.
            or (
                (printed := cards.mana_text(name)) is not None
                and any(cards.made_text(name, m) == printed for m in produced)
            )
            or (
                land_types_change
                and name in lands
                and not any(a["kind"] == "Mana" for a in cards.abilities(name))
            )
        ):
            tapped.append(name)
    # A mana ability activated as the action itself is not also a payment for it.
    own = [cast(str, action["card"])] if action["action"] == "Activate" else []
    named = own + [n for _, n in found]
    return tapped + counter_payments(cards, names=named, mana=mana)


def counter_payments(
    cards: Cards, *, names: list[str], mana: list[JsonObject]
) -> list[JsonObject]:
    """The mana made by removing a counter rather than by tapping, as Pentad Prism's, one
    entry for each mana. Vellum's taps don't list these sources, and left to itself Forge's AI
    keeps the counters and taps a land that the script needs later.
    """
    return [
        {
            "card": source,
            "color": SYMBOLS[cast(str, made["color"])].strip("{}"),
            "restricted": made["restricted"],
            "untapped": True,
        }
        for made in mana
        if (source := cast(str, made["source"])) not in names
        and removes_counter_for_mana(cards, source)
        for _ in range(cast(int, made.get("amount", 1)))
    ]


def removes_counter_for_mana(cards: Cards, name: str) -> bool:
    """Whether every mana ability of `name` costs only a counter removed from itself."""
    costs = [
        cast(list[JsonObject], cast(JsonObject, a.get("cost", {})).get("parts", []))
        for a in cards.abilities(name)
        if a["kind"] == "Mana" and not cast(JsonObject, a.get("cost", {})).get("mana")
    ]
    return bool(costs) and all(
        [(part["action"], part.get("of")) for part in parts]
        == [("RemoveCounter", "This")]
        for parts in costs
    )


def payment(
    action: JsonObject,
    actions: Sequence[JsonObject],
    trace: Sequence[JsonObject],
    index: int,
    *,
    own_mana_tap: bool = False,
) -> list[tuple[int, str]]:
    """The trace index and name of each permanent tapped to pay for the cast or activation
    `action` at `actions[index]`, excluding a tap that pays the ability's own cost."""
    paying = paying_position(actions, trace, index)
    if paying is None:
        return []
    position = paying[1]
    names = cast(list[str], position.get("taps", []))
    found = list(enumerate(names))
    if helped := forge_assist.amount(actions, trace, index, paying[0]):
        # The harness taps those as it answers how much that player pays.
        del found[: forge_assist.helper_taps(position, helped)]
    if action["action"] == "Activate":
        name = cast(str, action["card"])
        made = cast(list[JsonObject], position.get("mana", []))
        if name in names and (
            own_mana_tap
            or names.count(name) > sum(m.get("source") == name for m in made)
        ):
            del found[len(names) - 1 - names[::-1].index(name)]
    return found
