"""Mana symbols and activated ability cost text for the oracle exporters."""

from __future__ import annotations

import json
import re
from collections.abc import Sequence
from itertools import permutations
from typing import cast

from .keyword_costs import keyword_cost

Json = dict[str, object]

# A card's reference to itself in Oracle text, as "this land": XMage writes the card's name.
SELF_REFERENCE: re.Pattern[str] = re.compile(r" [Tt]his \w+")


def card_names(printed: str) -> list[str]:
    """How Oracle text can name a card: its full printed name, then its shortened legend name."""
    short = re.split(r",| the ", printed, maxsplit=1)[0].strip()
    return [printed, short] if short and short != printed else [printed]


def after_card_name(effect: str, printed: str) -> str | None:
    """What follows the card's name in an `effect` that starts with it, or None where it
    starts otherwise."""
    for name in card_names(printed):
        if match := re.match(rf"\s*{re.escape(name)}(?!\w)", effect):
            return effect[match.end() :]
    return None


def cut_card_name(effect: str, printed: str) -> str:
    """Truncates `effect` before the card's full printed name or shortened legend name.

    XMage's `AbilityImpl.toString()` keeps `{this}` or uses the full card name where
    Oracle text uses the name before `,` or ` the `, so stopping before it matches both.
    """
    for name in card_names(printed):
        match = re.search(rf"(?<!\w){re.escape(name)}(?!\w)", effect)
        if match is not None:
            effect = effect[: match.start()]
    return effect


# Vellum's colors of mana as XMage's mana symbols.
SYMBOLS: dict[str, str] = {
    "White": "{W}",
    "Blue": "{U}",
    "Black": "{B}",
    "Red": "{R}",
    "Green": "{G}",
    "Colorless": "{C}",
}

COUNTED_MANA: re.Pattern[str] = re.compile(r"(\{[WUBRGC]\}) for each .+")


def tap_text(
    ability: Json, abilities: Sequence[Json] = (), paragraphs: Sequence[str] = ()
) -> str | None:
    """The text of a mana ability that costs only tapping its source and makes one kind of
    mana, `{T}: Add` and what it makes, as XMage writes it, or the one ability of the card's
    `abilities` that makes a combination of colors; None for any other."""
    combined = combination_tap_text(ability, abilities, paragraphs)
    if combined is not None:
        return combined
    if ability.get("cost", {}) != {"parts": [{"action": "Tap", "of": "This"}]}:
        return None
    produces = cast(Json, ability["produces"])
    colors = cast(list[str], produces["colors"])
    if len(colors) != 1:
        return None
    return "{T}: Add " + SYMBOLS[colors[0]] * cast(int, produces["amount"])


def split_color_tap(
    paragraphs: list[str], colors: list[str], *, prefix: str = "{T}: Add "
) -> bool:
    """XMage implements a tap with a choice of printed colors, such as
    `{T}: Add {B} or {G}`, as a separate ability for each color. The same cost and
    effects in the next sentence, such as damage from a painland, apply to each."""
    if len(colors) not in (2, 3):
        return False
    offers: set[str] = set()
    for *first, last in permutations(SYMBOLS[color] for color in colors):
        joined = f"{first[0]} or" if len(first) == 1 else f"{', '.join(first)}, or"
        offers.add(f"{prefix}{joined} {last}")
    return any(p.split(". ")[0].rstrip(".") in offers for p in paragraphs)


def combination_tap_text(
    ability: Json, abilities: Sequence[Json], paragraphs: Sequence[str]
) -> str | None:
    """The text of `ability`, one of a card's `abilities`, where it is the only one that costs
    just a tap and makes mana in any combination of colors: "{T}: Add two mana in any
    combination of colors"."""

    def combines(candidate: Json) -> bool:
        return (
            candidate["kind"] == "Mana"
            and candidate.get("cost") == {"parts": [{"action": "Tap", "of": "This"}]}
            and cast(Json, candidate["produces"])["amount"] == 0
        )

    texts = [
        match[0]
        for p in paragraphs
        if (match := re.match(r"\{T\}: Add \w+ mana in any combination of colors", p))
    ]
    if len(texts) != 1 or not combines(ability):
        return None
    return texts[0] if sum(map(combines, abilities)) == 1 else None


def has_priced_mana(abilities: list[Json]) -> bool:
    """Whether any mana ability in `abilities` has a mana cost, such as a Signet."""
    return any(
        a["kind"] == "Mana" and bool(cast(Json, a.get("cost", {})).get("mana"))
        for a in abilities
    )


def has_variable_mana_tap(abilities: list[Json]) -> bool:
    """Whether the source's sole mana ability costs only a tap and has no fixed product."""
    mana = [a for a in abilities if a["kind"] == "Mana"]
    return (
        len(mana) == 1
        and mana[0].get("cost") == {"parts": [{"action": "Tap", "of": "This"}]}
        and cast(Json, mana[0]["produces"])["amount"] == 0
    )


def variable_tap_text(abilities: list[Json], paragraphs: list[str]) -> str | None:
    """How the text begins of the one tap ability whose product depends on the game: "{T}: Add",
    or "{T}: For each color among" the exiled cards."""
    if not has_variable_mana_tap(abilities):
        return None
    starts = ("{T}: Add", "{T}: For each color among")
    found = [s for p in paragraphs for s in starts if p.startswith(f"{s} ")]
    return found[0] if len(found) == 1 else None


def priced_mana_text(abilities: list[Json], paragraphs: list[str]) -> str | None:
    """The Oracle text prefix of a card's single priced or multi-term mana ability, for XMage's `tapSource`."""
    mana = [a for a in abilities if a["kind"] == "Mana"]
    if len(mana) != 1:
        return None
    produces = cast(Json, mana[0].get("produces", {}))
    has_mana_cost = bool(cast(Json, mana[0].get("cost", {})).get("mana"))
    is_multi_term = cast(int, produces.get("amount", 0)) == 0
    if not (has_mana_cost or is_multi_term):
        return None
    for p in paragraphs:
        if ": Add " in p:
            # XMage writes a card's reference to itself ("this land") as the card's name, so
            # the text that selects the ability stops before it.
            return SELF_REFERENCE.split(p, maxsplit=1)[0].rstrip(".")
    return None


#: The keyword a boast, exhaust or power-up ability is written with before its cost in Oracle
#: text, by the ability's `limit` fact.
LIMIT_KEYWORDS = {"Boast": "Boast", "Exhaust": "Exhaust", "PowerUp": "Power-up"}


def limit_prefix(ability: Json) -> str:
    """The keyword and dash before an ability's cost in its Oracle paragraph, as "Boast — ",
    or nothing for an ability without one."""
    keyword = LIMIT_KEYWORDS.get(cast(str, ability.get("limit", "")))
    return f"{keyword} \u2014 " if keyword else ""


#: A station symbol at the start of an Oracle paragraph, as "12+ | " (CR 722.2a). Both oracles
#: write the ability it gives without it.
STATION_SYMBOL: re.Pattern[str] = re.compile(r"\d+\+ \| ")

#: A flavor word or ability word and its dash at the start of an Oracle paragraph, as
#: "Search the Room — " (CR 207.2c): words without a mana symbol or colon.
WORD_PREFIX: re.Pattern[str] = re.compile(r"[^{}:\u2014]+ \u2014 ")


def word_prefix(paragraph: str, start: str) -> str | None:
    """The flavor or ability word, without its dash, written before `start` at the start of
    `paragraph`, as "Search the Room" in "Search the Room — {5}{U}: Roll a d20.", or None
    where `paragraph` does not start so."""
    prefix = WORD_PREFIX.match(paragraph)
    if prefix is None or not paragraph[prefix.end() :].startswith(start):
        return None
    return prefix.group()[: -len(" \u2014 ")]


def removes_counter(cost: Json) -> bool:
    """Whether a mana ability's `cost` is removing a counter from its source, with or without
    {T}, and no mana."""
    parts = cast(list[Json], cost.get("parts", []))
    actions = sorted(cast(str, p["action"]) for p in parts if p.get("of") == "This")
    return (
        not cost.get("mana")
        and len(actions) == len(parts)
        and actions in (["RemoveCounter"], ["RemoveCounter", "Tap"])
    )


def untapped_counter_mana(abilities: list[Json]) -> bool:
    """Whether a mana ability costs only removing a counter from its source, as Pentad Prism's
    does, so the trace records its mana but no tap of it."""
    tap: Json = {"action": "Tap", "of": "This"}
    return any(
        a["kind"] == "Mana"
        and removes_counter(cast(Json, a.get("cost", {})))
        and tap not in cast(list[Json], cast(Json, a.get("cost", {})).get("parts", []))
        for a in abilities
    )


def untapped_taps(abilities: list[Json], made: Json) -> int:
    """How many activations made `made` with no tap of the source in the trace: one for each
    mana where the ability costs a counter, as Pentad Prism's does, and one where every mana
    ability costs mana and no tap, as Barrels of Blasting Jelly's does."""
    if untapped_counter_mana(abilities):
        return cast(int, made.get("amount", 1))
    tap: Json = {"action": "Tap", "of": "This"}
    costs = [cast(Json, a.get("cost", {})) for a in abilities if a["kind"] == "Mana"]
    priced = bool(costs) and all(
        c.get("mana") and tap not in cast(list[Json], c.get("parts", [])) for c in costs
    )
    return int(priced)


def counted_removal_text(
    ability: Json, cost: Json, parts: list[Json], paragraphs: list[str]
) -> str | None:
    """The text of a mana ability whose cost removes X or any number of counters from its
    source, up to the kind of mana it adds, "{T}, Remove any number of storage counters from
    this land: Add {W}", or None for any other. The oracles word what follows in their own
    ways, and "this way" would read as a name of the card, as "this land" is."""
    if not any(part.get("counted") for part in parts):
        return None
    prefix = cost_text(ability, cost, parts)
    if prefix is None:
        return None
    written = [p for p in paragraphs if p.startswith(prefix.removesuffix(":"))]
    if len(written) != 1:
        return None
    return re.split(r"\.|, then | for each ", written[0], maxsplit=1)[0]


def counted_removal_made(
    abilities: list[Json], paragraphs: list[str], made: list[Json]
) -> tuple[str, int] | None:
    """The text of the ability that made `made` for a number of counters its controller chose,
    and that number, or None. Only of an ability with {T} and no mana price that adds one mana
    of one kind for each counter, and no other mana."""
    if any(m["restricted"] for m in made):
        return None
    colors = {cast(str, m["color"]) for m in made}
    for ability in abilities:
        cost = cast(Json, ability.get("cost", {}))
        parts = cast(list[Json], cost.get("parts", []))
        if ability["kind"] != "Mana" or cost.get("mana") or len(parts) != 2:
            continue
        text = counted_removal_text(ability, cost, parts, paragraphs)
        added = re.search(r": Add (\{[^{}]+\})$", text or "")
        if (
            text
            and added
            and any(p.startswith(f"{text} for each ") for p in paragraphs)
            and colors == {c for c in SYMBOLS if SYMBOLS[c] == added[1]}
        ):
            return text, sum(cast(int, m.get("amount", 1)) for m in made)
    return None


def priced_ability_text(
    ability: Json, paragraphs: list[str], *, payment: bool = False
) -> str | None:
    if ability["kind"] != "Mana":
        return None
    cost = cast(Json, ability.get("cost", {}))
    parts = cast(list[Json], cost.get("parts", []))
    tap: Json = {"action": "Tap", "of": "This"}
    sacrifice = {"action": "Sacrifice", "of": "This"}
    # "{T}, Remove a mining counter from this land:" has no mana, but each activation spends a
    # counter, so XMage is told which ability to activate as for a mana price.
    removes = removes_counter(cost)
    if not payment and not parts and not cost.get("mana"):
        # "{0}: Add X mana in any combination of {U} and/or {R}, where X is ...": the facts
        # write a cost of {0} as no mana.
        free = [p for p in paragraphs if p.startswith("{0}: Add ")]
        return free[0].split(", where ")[0] if len(free) == 1 else None
    if not payment and (start := explicit_mana_text(ability, cost, parts, paragraphs)):
        return start
    if not payment and (text := counted_removal_text(ability, cost, parts, paragraphs)):
        return text
    # A fixed bundle comes from one tap. Match the whole bundle before one of
    # its colors can be mistaken for the output of a granted ability.
    if payment and not cost.get("mana") and parts == [tap]:
        produces = cast(Json, ability["produces"])
        if produces["amount"] == 0:
            fixed = [
                match[1]
                for paragraph in paragraphs
                if (
                    match := re.fullmatch(
                        r"(\{T\}: Add (?:\{[WUBRGC]\}){2,})\.?", paragraph
                    )
                )
            ]
            return fixed[0] if len(fixed) == 1 else None
    if not cost.get("mana") and not removes:
        # An explicit activation names the ability. A payment trace names only
        # the mana, which the same land may also produce without sacrificing it.
        if not payment and parts == [tap, sacrifice]:
            prefix = "{T}, Sacrifice"
            if sum(p.startswith(prefix) for p in paragraphs) == 1:
                return prefix
        return None
    exert: Json = {"action": "Exert", "of": "This"}
    exerts = payment and parts == [tap, exert]
    # "{1}{U}, {T}, Exile seven cards from your graveyard: Add {U}." The harnesses leave which
    # cards go to the oracle, so a scenario gives it no choice that matters.
    exiles = parts[:1] == [tap] and [
        (p["action"], p.get("of"), p.get("zone")) for p in parts[1:]
    ] == [("Exile", "Chosen", "Graveyard")]
    # "{1}, {T}, Pay 1 life: Add one mana of any color." Each oracle pays the life itself.
    pays_life = (
        payment and parts[:1] == [tap] and [p["action"] for p in parts[1:]] == ["Life"]
    )
    # No part but mana: "{1}: Add one mana of any color. Activate only once each turn."
    if (
        not removes
        and not exerts
        and not exiles
        and not pays_life
        and parts not in ([], [tap], [tap, sacrifice])
    ):
        return None
    prefix = cost_text(ability, cost, [tap] if exerts or exiles else parts)
    if prefix is None:
        return None
    pattern = re.escape(prefix)
    if exerts:
        # CR 701.43a: exerting is a cost of its own, "{R}, {T}, Exert this land: Add {R}{R}."
        pattern = re.escape(prefix.removesuffix(":")) + r", Exert this \w+:"
    elif exiles:
        pattern = re.escape(prefix.removesuffix(":"))
        pattern += r", Exile \w+ cards? from your graveyard:"
    elif sacrifice in parts or removes:
        pattern += r" (from )?this \w+:"
    produces = cast(Json, ability["produces"])
    colors = cast(list[str], produces["colors"])
    amount = cast(int, produces["amount"])
    if payment and not amount and cost.get("mana") and parts == [tap]:
        # A priced tap can count colors as it resolves. Both oracles compute the
        # product themselves, so identify the ability by its cost and instruction.
        each = prefix + " For each color among"
        if sum(p.startswith(each + " ") for p in paragraphs) == 1:
            return each
    start = " Add "
    if amount and len(colors) == 1:
        start += SYMBOLS[colors[0]] * amount
    elif amount == 1 and set(colors) == set(SYMBOLS) - {"Colorless"}:
        start += "one mana of any color"
    keyword = limit_prefix(ability)
    matches = [
        p[len(keyword) :]
        for p in paragraphs
        if p.startswith(keyword)
        and re.match(pattern + re.escape(start), p[len(keyword) :])
    ]
    if len(matches) != 1:
        return None
    return matches[0].split(".")[0]


def explicit_mana_text(
    ability: Json, cost: Json, parts: list[Json], paragraphs: list[str]
) -> str | None:
    """The cost that names a mana ability which sacrifices its source for no mana, "Sacrifice
    this creature: Add {B}.", or whose cost its payer chooses what to tap or sacrifice for,
    "Tap an untapped Druid you control: Add {G}.": as the paragraph starts, up to the words
    XMage writes otherwise. None for another ability, or where paragraphs don't tell it apart.
    """
    chosen = any(
        p.get("of") == "Chosen" and p["action"] in ("Tap", "Sacrifice") for p in parts
    )
    if not chosen and parts != [{"action": "Sacrifice", "of": "This"}]:
        return None
    prefix = cost_text(ability, cost, parts)
    if prefix is None:
        return None
    written = [p for p in paragraphs if p.startswith(prefix) and ": Add " in p]
    return prefix if len(written) == 1 else None


def sacrifice_tap_text(abilities: list[Json], made: Json) -> str | None:
    """Svyelunite Temple's "{T}, Sacrifice this land: Add {U}{U}", which XMage's own payment
    never activates, as XMage words it, where it made `made`."""
    cost = {
        "parts": [
            {"action": "Tap", "of": "This"},
            {"action": "Sacrifice", "of": "This"},
        ]
    }
    color, amount = cast(str, made["color"]), cast(int, made.get("amount", 1))
    found = [
        cast(int, produces["amount"])
        for ability in abilities
        if ability["kind"] == "Mana"
        and ability.get("cost") == cost
        and (produces := cast(Json, ability["produces"]))["colors"] == [color]
        # A replacement such as Mana Reflection's multiplies what the ability makes (CR
        # 106.12b), where XMage's text still names the printed amount.
        and amount % cast(int, produces["amount"]) == 0
    ]
    if not found:
        return None
    printed = amount if amount in found else max(found)
    return "{T}, Sacrifice {this}: Add " + SYMBOLS[color] * printed


def restricted_life_text(abilities: list[Json], made: Json) -> str | None:
    """Voldaren Estate's "{T}, Pay 1 life: Add one mana of any color. Spend this mana only
    to ...", as XMage's text starts, where it made `made`."""
    if not made["restricted"] or made.get("amount", 1) != 1:
        return None
    found = []
    for ability in abilities:
        cost = cast(Json, ability.get("cost", {}))
        parts = cast(list[Json], cost.get("parts", []))
        if (
            ability["kind"] != "Mana"
            or not ability.get("restricted")
            or cost.get("mana")
            or [p["action"] for p in parts] != ["Tap", "Life"]
        ):
            continue
        colors = cast(list[str], cast(Json, ability["produces"])["colors"])
        if set(colors) == set(SYMBOLS) - {"Colorless"}:
            found.append(
                f"{{T}}, Pay {parts[1]['amount']} life: Add one mana of any color"
            )
    return found[0] if len(found) == 1 else None


def priced_made_text(
    abilities: list[Json], paragraphs: list[str], made: list[Json]
) -> str | None:
    """Select a priced ability whose Oracle production matches the recorded mana. Mana that
    remembers something is `restricted`: a limit on what it pays, or what it gives the spell.
    """
    restricted = {bool(m["restricted"]) for m in made}
    if len(restricted) != 1:
        return None
    symbols = sorted(
        SYMBOLS[cast(str, m["color"])]
        for m in made
        for _ in range(cast(int, m.get("amount", 1)))
    )
    matches = []
    for ability in abilities:
        if bool(ability.get("restricted")) not in restricted:
            continue
        text = priced_ability_text(ability, paragraphs, payment=True)
        if text is None:
            continue
        production = text.partition(": Add ")[2]
        counted = COUNTED_MANA.fullmatch(production)
        if text.endswith(": For each color among"):
            if len(set(symbols)) == len(symbols) and "{C}" not in symbols:
                matches.append(text)
        elif counted:
            # The oracle calculates the amount when the ability resolves.
            if set(symbols) == {counted[1]}:
                matches.append(text)
        elif production == "one mana of any color":
            if len(symbols) == 1 and symbols[0] != "{C}":
                matches.append(text)
        else:
            options = production.replace(" or ", ",").split(",")
            if any(
                sorted(re.findall(r"\{[^{}]+\}", option)) == symbols
                for option in options
            ):
                matches.append(text)
    return matches[0] if len(matches) == 1 else None


def life_tap_text(
    abilities: list[Json], made: Json, paragraphs: list[str] | None = None
) -> str | None:
    """XMage's text for a tap that pays life to make one unrestricted mana. When the
    printed text offers one of several named colors, XMage splits it into separate
    abilities with the same cost."""
    if made["restricted"] or made.get("amount", 1) != 1:
        return None
    for ability in abilities:
        cost = cast(Json, ability.get("cost", {}))
        parts = cast(list[Json], cost.get("parts", []))
        if (
            ability["kind"] != "Mana"
            or ability.get("restricted")
            or cost.get("mana")
            or [p["action"] for p in parts] != ["Tap", "Life"]
        ):
            continue
        produces = cast(Json, ability["produces"])
        colors = cast(list[str], produces["colors"])
        if produces["amount"] != 1 or made["color"] not in colors:
            continue
        prefix = f"{{T}}, Pay {parts[1]['amount']} life: Add "
        if colors == [made["color"]] or (
            paragraphs is not None
            and split_color_tap(paragraphs, colors, prefix=prefix)
        ):
            return prefix + SYMBOLS[cast(str, made["color"])]
        if len(colors) == len(SYMBOLS) - 1:
            return prefix + "one mana of any color"
    return None


def before_short_name(text: str, card: str) -> str:
    """`text` up to a legendary card's short name for itself, as "Marwyn" for Marwyn, the
    Nurturer, which XMage's ability text writes as the card itself."""
    short, comma, _ = card.partition(", ")
    return re.split(rf"\b{re.escape(short)}\b", text)[0].rstrip() if comma else text


def split_mana_ability(text: str, colors: list[str]) -> str:
    """XMage offers a separate fixed activation for each product of a filter land, with the
    colors in the order the card prints them ({G}{U} on Flooded Grove)."""
    cost, _, made = text.partition(": Add ")
    printed = sorted(
        ((c, s) for c, s in SYMBOLS.items() if s in made),
        key=lambda pair: made.index(pair[1]),
    )
    return cost + ": Add " + "".join(s * colors.count(c) for c, s in printed)


def made_for_taps(taps: list[str], mana: list[Json]) -> list[list[Json]]:
    """Group production by tap. For repeated names, each earlier tap takes one entry."""
    remaining = list(mana)
    result: list[list[Json]] = []
    for i, source in enumerate(taps):
        matching = [m for m in remaining if m["source"] == source]
        if source in taps[i + 1 :]:
            matching = matching[:1]
        for made in matching:
            remaining.remove(made)
        result.append(matching)
    return result


from .mana_cost_text import (  # noqa: E402
    CHOSEN_COSTS,
    MANA_PARAGRAPH,
    NUMBER_WORDS,
    cost_text,
    count_word,
    equip_line,
    loyalty_text,
    nonmana_paragraphs,
    rule_start,
    shared_start,
    typecycling_line,
)
