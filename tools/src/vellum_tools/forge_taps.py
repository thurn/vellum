"""Describe the tap that made the mana a payment's trace records, for the Forge harness."""

from __future__ import annotations

import re
from typing import cast

from .card_facts import Cards, SYMBOLS
from .mana_symbols import count_word, has_variable_mana_tap, priced_ability_text

JsonObject = dict[str, object]


def priced_tap_selector(
    cards: Cards, name: str, mana: list[JsonObject], *, paid: bool
) -> str | None:
    """Match an ability with a recorded mana price even if it makes a color combination
    or a replacement increases the amount it makes (CR 106.12b).
    """
    selector = cards.priced_made_text(name, mana, paid=paid)
    if selector is not None or not paid or not mana or name in cards.modal_back:
        return selector
    units = sum(cast(int, m.get("amount", 1)) for m in mana)
    if units < 2 or any(m["color"] == "Colorless" for m in mana):
        return None
    combination = f"Add {count_word(units)} mana in any combination of colors"
    restrictions = {m["restricted"] for m in mana}
    if len(restrictions) != 1:
        return None
    paragraphs = cards.paragraphs(name)
    tap = {"action": "Tap", "of": "This"}
    matches = []
    for ability in cards.abilities(name):
        cost = cast(JsonObject, ability.get("cost", {}))
        if (
            ability["kind"] != "Mana"
            or not cost.get("mana")
            or cost.get("parts") != [tap]
            or bool(ability.get("restricted")) not in restrictions
        ):
            continue
        text = priced_ability_text(ability, paragraphs, payment=True)
        if text and (
            text.endswith(combination)
            or len({m["color"] for m in mana}) == 1
            and text.endswith("Add one mana of any color")
        ):
            matches.append(text)
    return matches[0] if len(matches) == 1 else None


def makes_one_of_several(cards: Cards, name: str, made: JsonObject) -> bool:
    """Whether `made`, more than one mana of one color, is what a tap ability of `name` that
    offers a choice of colors makes."""
    amount = cast(int, made.get("amount", 1))
    return amount > 1 and any(
        a["kind"] == "Mana"
        and a.get("cost") == {"parts": [{"action": "Tap", "of": "This"}]}
        and cast(JsonObject, a["produces"]).get("amount") == amount
        and len(cast(list[str], cast(JsonObject, a["produces"])["colors"])) > 1
        and made["color"] in cast(list[str], cast(JsonObject, a["produces"])["colors"])
        for a in cards.abilities(name)
    )


def adds_all(paragraph: str, mana: list[JsonObject]) -> bool:
    """Whether `paragraph` is a tap ability that adds several mana, and `mana` is all of it.
    The trace records one entry for each color of such an ability, as Boros Garrison's "{T}:
    Add {R}{W}.", so no single entry is what the ability makes."""
    added = re.fullmatch(r"\{T\}: Add ((?:\{[WUBRGC]\}){2,})\.", paragraph)
    made = [
        SYMBOLS[cast(str, m["color"])]
        for m in mana
        for _ in range(cast(int, m.get("amount", 1)))
    ]
    return added is not None and sorted(re.findall(r"\{.\}", added[1])) == sorted(made)


def sacrificed_for_colors(
    cards: Cards, name: str, mana: list[JsonObject]
) -> JsonObject | None:
    """The tap of a source sacrificed for several colors at once, as Irrigation Ditch's
    "{T}, Sacrifice this land: Add {G}{U}". The trace records one entry per color, so no
    single color names the ability: the harness takes it by the mana it says it adds."""
    colors = [SYMBOLS[cast(str, m["color"])] for m in mana]
    if len(set(colors)) < 2:
        return None
    for paragraph in cards.paragraphs(name):
        found = re.fullmatch(
            r"\{T\}, Sacrifice [^:]+: Add ((?:\{[WUBRG]\})+)\.", paragraph
        )
        if found and sorted(re.findall(r"\{.\}", found[1])) == sorted(colors):
            return {
                "card": name,
                "ability": f": Add {found[1]}",
                "colors": " ".join(c.strip("{}") for c in colors),
            }
    return None


def chosen_color_tap(
    cards: Cards, name: str, mana: list[JsonObject], *, priced: bool
) -> JsonObject | None:
    """The tap of a source whose ability asks for a color as it resolves, as Nykthos's "{2},
    {T}: Choose a color. Add an amount of mana of that color equal to your devotion to that
    color." The color is what the trace says it made. Only a `priced` tap had a mana cost.
    """
    if len({m["color"] for m in mana}) != 1:
        return None
    price = r"(?:\{\w+\})+, " if priced else ""
    for paragraph in cards.paragraphs(name):
        found = re.match(
            rf"({price}\{{T\}}: Choose a color)\. Add an amount of mana of that color",
            paragraph,
        )
        if found:
            color = SYMBOLS[cast(str, mana[0]["color"])].strip("{}")
            return {"card": name, "ability": found[1], "colors": color}
    return None


def each_color_tap(
    cards: Cards, name: str, mana: list[JsonObject]
) -> JsonObject | None:
    """The tap of a source that makes one mana of each of several colors, as Bloom Tender's
    "{T}: For each color among permanents you control, add one mana of that color." The trace
    records one entry per color. Forge counts the colors itself as the ability resolves.
    """
    text = "{T}: For each color among"
    if (
        not mana
        or name in cards.modal_back
        or not has_variable_mana_tap(cards.abilities(name))
        # An ability word may come first: "Vivid — {T}: For each color among ...".
        or not any(text in paragraph for paragraph in cards.paragraphs(name))
    ):
        return None
    colors = " ".join(SYMBOLS[cast(str, m["color"])].strip("{}") for m in mana)
    return {"card": name, "ability": text, "colors": colors}


def exiles_itself_for_mana(cards: Cards, made: JsonObject) -> bool:
    """Whether the mana `made` came from a mana ability whose only cost is exiling its own
    card, which works from its owner's hand, as "Exile this card from your hand: Add {R}."
    does."""
    produces = {"colors": [made["color"]], "amount": made.get("amount", 1)}
    return any(
        a["kind"] == "Mana"
        and a.get("cost") == {"parts": [{"action": "Exile", "of": "This"}]}
        and a.get("produces") == produces
        for a in cards.abilities(cast(str, made["source"]))
    )


def recorded_tap(
    cards: Cards, name: str, mana: list[JsonObject], *, gains_types: bool = False
) -> JsonObject | None:
    """The recorded ability that tapped the source, with its sacrifice cost if it had one.
    A land that `gains_types` may have made colored mana through a gained basic land type
    (CR 305.6), so it is not taken to have been sacrificed."""
    made = next((made for made in mana if made["source"] == name), None)
    if made is None:
        return None
    color = SYMBOLS[cast(str, made["color"])].strip("{}")
    tap = {"card": name, "color": color, "restricted": made["restricted"]}
    # Replay a tap that sacrificed its source before Forge pays the rest of the spell.
    # If the only blue source has to make two mana, tapping the other lands alone
    # can leave Forge's payment solver unable to cast the spell.
    cost = {
        "parts": [
            {"action": "Tap", "of": "This"},
            {"action": "Sacrifice", "of": "This"},
        ]
    }
    amount = made.get("amount", 1)
    sacrificed = name not in cards.modal_back and any(
        a["kind"] == "Mana" and a.get("cost") == cost
        # "Add one mana of any color" lists every color it can make.
        and made["color"]
        in cast(list[str], cast(JsonObject, a["produces"]).get("colors", []))
        and cast(JsonObject, a["produces"]).get("amount") == amount
        and bool(a.get("restricted")) == made["restricted"]
        for a in cards.abilities(name)
    )
    if cards.made_text(name, made) is not None:
        if sacrificed and amount != 1:
            # Another card in the scenario may grant "{T}: Add {G}{G}", which the source need
            # not have: Havenwood Battleground may have been sacrificed for its {G}{G}. The
            # harness sees which abilities it has, and needs the amount to tell them apart.
            return {**tap, "units": amount}
        return tap
    if gains_types and color != "C":
        return None
    return {**tap, "amount": amount, "sacrifice": True} if sacrificed else None


def life_tap(cards: Cards, name: str, mana: list[JsonObject]) -> JsonObject | None:
    """The tap that made the only mana in `mana` with an ability whose cost is {T} and life,
    such as `{T}, Pay 1 life: Add {R}`. An ability that lists no colors, as Horizon of
    Progress's does, makes a type that depends on the game state."""
    if len(mana) != 1 or mana[0].get("amount", 1) != 1:
        return None
    [made] = mana
    for ability in cards.abilities(name):
        if ability["kind"] != "Mana":
            continue
        parts = cast(JsonObject, ability.get("cost", {})).get("parts", [])
        if (
            [part["action"] for part in cast(list[JsonObject], parts)]
            == ["Tap", "Life"]
            and made["color"]
            in (
                cast(list[str], cast(JsonObject, ability["produces"])["colors"])
                or [made["color"]]
            )
            and bool(ability.get("restricted")) == made["restricted"]
        ):
            color = SYMBOLS[cast(str, made["color"])].strip("{}")
            return {"card": name, "color": color, "restricted": made["restricted"]}
    return None
