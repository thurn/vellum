"""Mana symbols and activated ability cost text for the oracle exporters."""

from __future__ import annotations

import json
import re
from collections.abc import Sequence
from itertools import permutations
from typing import cast

Json = dict[str, object]

# A card's reference to itself in Oracle text, as "this land": XMage writes the card's name.
SELF_REFERENCE: re.Pattern[str] = re.compile(r" [Tt]his \w+")


def cut_card_name(effect: str, printed: str) -> str:
    """Truncates `effect` before the card's full printed name or shortened legend name.

    XMage's `AbilityImpl.toString()` keeps `{this}` or uses the full card name where
    Oracle text uses the name before `,` or ` the `, so stopping before it matches both.
    """
    names = [printed]
    short = re.split(r",| the ", printed, maxsplit=1)[0].strip()
    if short and short != printed:
        names.append(short)
    for name in names:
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


def split_color_tap(paragraphs: list[str], colors: list[str]) -> bool:
    """XMage implements a tap printed as `{T}: Add {B} or {G}`, or as
    `{T}: Add {U}, {R}, or {W}`, as one fixed-color ability for each color. What follows
    that sentence, as a painland's damage, each of those abilities does too."""
    if len(colors) not in (2, 3):
        return False
    offers: set[str] = set()
    for *first, last in permutations(SYMBOLS[color] for color in colors):
        joined = f"{first[0]} or" if len(first) == 1 else f"{', '.join(first)}, or"
        offers.add(f"{{T}}: Add {joined} {last}")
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
    # No part but mana: "{1}: Add one mana of any color. Activate only once each turn."
    if not removes and not exerts and parts not in ([], [tap], [tap, sacrifice]):
        return None
    prefix = cost_text(ability, cost, [tap] if exerts else parts)
    if prefix is None:
        return None
    pattern = re.escape(prefix)
    if exerts:
        # CR 701.43a: exerting is a cost of its own, "{R}, {T}, Exert this land: Add {R}{R}."
        pattern = re.escape(prefix.removesuffix(":")) + r", Exert this \w+:"
    elif sacrifice in parts or removes:
        pattern += r" (from )?this \w+:"
    produces = cast(Json, ability["produces"])
    colors = cast(list[str], produces["colors"])
    amount = cast(int, produces["amount"])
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
        if counted:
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


def granted_life_text(granted: list[Json], made: Json) -> str | None:
    """The text of the ability among `granted` that costs {T} and life and made `made`, one
    unrestricted mana: "{T}, Pay 1 life: Add one mana of any color"."""
    if made["restricted"] or made.get("amount", 1) != 1:
        return None
    for ability in granted:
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
        if colors == [made["color"]]:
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


# Counter kinds as their name in a cost's text, where it is not the kind in lower case.
_COUNTER_WORDS: dict[str, str] = {"PlusOne": "+1/+1", "MinusOne": "-1/-1"}

# How many counters a cost removes, as Oracle text spells the number.
NUMBER_WORDS: tuple[str, ...] = tuple(
    "zero one two three four five six seven eight nine ten eleven twelve".split()
)


# The actions of a cost whose objects its payer chooses, written as their first word.
CHOSEN_COSTS = ("Sacrifice", "Discard", "Exile", "Tap")


def shared_start(
    ability: Json, abilities: Sequence[Json], written: list[str]
) -> str | None:
    """Which of the Oracle paragraphs `written`, all starting with the same cost words, is
    `ability`'s: the card's `abilities` of those words are listed in the order their
    paragraphs are printed. None where the two don't pair off."""
    if len(written) == 1:
        return written[0]

    def words(a: Json) -> str | None:
        cost = cast(Json, a.get("cost", {}))
        parts = cast(list[Json], cost.get("parts", []))
        if a["kind"] == "Loyalty":
            return loyalty_text(parts[0])
        return cost_text(a, cost, parts)

    peers = [
        a
        for a in abilities
        if a["kind"] == ability["kind"] and words(a) == words(ability)
    ]
    if len(peers) != len(written) or ability not in peers:
        return None
    return written[peers.index(ability)]


def typecycling_line(
    ability: Json,
    cost: Json,
    parts: list[Json],
    paragraphs: list[str],
    abilities: Sequence[Json] = (),
) -> str | None:
    """The keyword and cost of a typecycling ability (CR 702.29e), "Swampcycling {2}" or
    "Basic landcycling {1}", as the card's Oracle `paragraphs` print it; None for any other
    ability, and where no one keyword has the cost."""
    discards = [(p["action"], p.get("of")) for p in parts] == [("Discard", "This")]
    kinds = [i["kind"] for i in cast(list[Json], ability.get("instructions", []))]
    if not discards or "Search" not in kinds or "mana" not in cost:
        return None
    mana = re.escape(cast(str, cost["mana"]))
    lines = [
        found
        for p in paragraphs
        for found in re.findall(rf"(?:^|, )([A-Za-z ]*cycling) {mana}(?![{{\w])", p)
    ]
    if not lines:
        return None
    if len(set(lines)) == 1:
        line = lines[0]
    elif len(named := _naming_subtype(set(lines), ability)) == 1:
        line = named[0]
    else:
        # The abilities are listed in the order the line prints their keywords.
        peers = [a for a in abilities if a.get("cost") == ability.get("cost")]
        if len(peers) != len(lines) or ability not in peers:
            return None
        line = lines[peers.index(ability)]
    return f"{line[0].upper()}{line[1:]} {cost['mana']}"


def _naming_subtype(lines: set[str], ability: Json) -> list[str]:
    """The typecycling keywords whose land type the ability's search names, as
    "Islandcycling" names Island. A definition may list them in another order."""
    said = json.dumps(ability.get("instructions", [])).lower()
    return [
        line
        for line in lines
        if f'"{line.lower().removesuffix("cycling").strip()}"' in said
    ]


def cost_text(ability: Json, cost: Json, parts: list[Json]) -> str | None:
    """XMage's activation cost prefix, including a colon for a complete cost."""
    keyword = keyword_cost(ability, cost, parts)
    discards_this = [p["action"] for p in parts] == ["Discard"] and parts[0].get(
        "of"
    ) == "This"
    if keyword is not None or discards_this:
        return keyword
    words: list[str] = []
    if "mana" in cost:
        words.append(cast(str, cost["mana"]))
    if {"action": "Tap", "of": "This"} in parts:
        words.append("{T}")
    if {"action": "Untap", "of": "This"} in parts:
        # CR 107.6: the untap symbol.
        words.append("{Q}")
    for part in parts:
        if part["action"] == "SpendOnlyOnX":
            # Both engines select the ability by the cost before the colon. The spending
            # restriction appears after the effect, and the activation still costs {X}.
            continue
        if part["action"] == "Mill":
            # CR 701.17b: milling as a cost, "Mill a card" or "Mill N cards".
            count = cast(int, part["count"])
            words.append(
                "Mill a card" if count == 1 else f"Mill {NUMBER_WORDS[count]} cards"
            )
            continue
        if part["action"] == "Life":
            # CR 119.4: paying life is a cost of its own, written "Pay N life".
            words.append(f"Pay {part['amount']} life")
            continue
        if part["action"] == "LifeX":
            # CR 107.3a: the X that the ability's {X} announces, "Pay X life".
            words.append("Pay X life")
            continue
        if part["action"] == "PayCounters" and part["counter"] == "Energy":
            # CR 107.14: "To pay {E}, a player removes one energy counter from themselves."
            # Oracle text and XMage repeat the symbol up to five times: "Pay six {E}".
            count = cast(int, part["count"])
            spelled = 5 < count < len(NUMBER_WORDS)
            words.append(
                f"Pay {NUMBER_WORDS[count]} {{E}}"
                if spelled
                else "Pay " + "{E}" * count
            )
            continue
        if part["action"] == "PayCountersX" and part["counter"] == "Energy":
            # CR 107.3a: the X is announced as the ability is activated, "Pay X {E}".
            words.append("Pay X {E}")
            continue
        if part["action"] == "DiscardHand":
            words.append("Discard your hand")
            continue
        if part["action"] == "ReturnToHand" and part.get("of") == "Chosen":
            return ", ".join([*words, "Return "])
        if part["action"] == "RemoveCounter" and part.get("of") == "Chosen":
            # "Remove two +1/+1 counters from among artifacts you control".
            kind = cast("str | None", part.get("counter"))
            counter = (
                "" if kind is None else _COUNTER_WORDS.get(kind, kind.lower()) + " "
            )
            # Or "Remove X +1/+1 counters from among creatures you control".
            count = (
                "X" if part.get("exactly_x") else NUMBER_WORDS[cast(int, part["count"])]
            )
            return ", ".join([*words, f"Remove {count} {counter}counters from among"])
        if "total_mana_value" in part:
            if part.get("filtered"):
                # "Exile any number of historic cards from your graveyard with total mana
                # value 30 or greater", which is no keyword.
                return ", ".join([*words, "Exile any number of"])
            # Both oracles name the keyword, not the exile it means (see CR 701.59a).
            return ", ".join([*words, f"Collect evidence {part['total_mana_value']}"])
        if part.get("of") == "Chosen" and part["action"] in CHOSEN_COSTS:
            # "Sacrifice a creature", "Discard a card", "Exile a card from your
            # graveyard" and "Tap an untapped Wizard you control", as the card's text goes
            # on: the count and the filter's words are left to the text.
            return ", ".join([*words, cast(str, part["action"])])
        if part["action"] == "Process":
            # "Put a card an opponent owns from exile into that player's graveyard".
            return ", ".join([*words, "Put"])
        if part.get("of") == "Granter":
            # "Exile The Dominion Bracelet" and "Tap Fishing Pole", the permanent that
            # granted the ability: its name is left to the card's text.
            return ", ".join([*words, cast(str, part["action"])])
        if part.get("of") != "This":
            return None
        action = part["action"]
        if action in ("Tap", "Untap"):
            continue
        if action in ("Sacrifice", "Exert"):
            # "Exert Basri": the name is left to the card's text.
            return ", ".join([*words, action])
        if action == "Exile":
            # "Exile this card from your graveyard", as the card's text goes on.
            return ", ".join([*words, "Exile"])
        if action == "ReturnToHand":
            # "Return this land to its owner's hand", as the card's text goes on.
            return ", ".join([*words, "Return"])
        if action == "Bottom":
            # "Put this creature on the bottom of its owner's library", as the card's text goes on.
            return ", ".join([*words, "Put"])
        if action == "Reveal":
            # "Reveal this card from your hand", as the card's text goes on.
            return ", ".join([*words, "Reveal"])
        if action == "PutCounters":
            # "Put a page counter on this artifact", or "Put two page counters on" it.
            kind = cast(str, part["counter"])
            counter = _COUNTER_WORDS.get(kind, kind.lower())
            count = cast(int, part["amount"])
            if count > 1:
                return ", ".join(
                    [*words, f"Put {NUMBER_WORDS[count]} {counter} counters"]
                )
            article = "an" if counter[0] in "aeiou" else "a"
            return ", ".join([*words, f"Put {article} {counter} counter"])
        if action == "RemoveCounter":
            # A counter of any kind has no `counter`: "Remove a counter from this creature".
            kind = cast("str | None", part.get("counter"))
            counter = (
                "" if kind is None else _COUNTER_WORDS.get(kind, kind.lower()) + " "
            )
            article = "an" if counter[:1] in tuple("aeiou") else "a"
            return ", ".join([*words, f"Remove {article} {counter}counter"])
        if action == "RemoveCounters":
            # "Remove two +1/+1 counters from this creature", the count spelled out.
            kind = cast("str | None", part.get("counter"))
            counter = (
                "" if kind is None else _COUNTER_WORDS.get(kind, kind.lower()) + " "
            )
            # Or "Remove X", "Remove any number of" and "Remove all" of them.
            open_number = cast("str | None", part.get("counted"))
            count = open_number or NUMBER_WORDS[cast(int, part["count"])]
            return ", ".join([*words, f"Remove {count} {counter}counters"])
        return None
    if not words and not parts and ability.get("kind") == "Activated":
        # "{0}: Regenerate enchanted creature.": the facts write {0} as no mana.
        return "{0}:"
    return ", ".join(words) + ":" if words else None


def keyword_cost(ability: Json, cost: Json, parts: list[Json]) -> str | None:
    """An activated ability's keyword and its cost where its cost is a keyword's (cycling,
    crew, waterbend) or the ability is a keyword's (equip, reconfigure, level up, encore), as its text starts; None for any
    other."""
    if ability.get("channel"):
        return "Channel"
    if ability.get("special_action") == "Plot":
        # CR 702.170a: "Plot [cost]" is the special action of exiling this card for its cost.
        return f"Plot {cost.get('mana', '')}"
    if ability.get("special_action"):
        # CR 702.143a: foretell's special action costs {2}, which its line doesn't print: the
        # line's cost is the foretold card's, so only the keyword names it.
        return cast(str, ability["special_action"])
    if ability.get("graveyard_keyword"):
        # CR 702.84a, 702.97a, 702.128a, 702.129a: "Unearth [cost]", "Scavenge [cost]",
        # "Embalm [cost]" and "Eternalize [cost]" are activated abilities of a graveyard
        # card, named by the keyword.
        return f"{ability['graveyard_keyword']} {cost.get('mana', '')}"
    if ability.get("reconfigure"):
        # CR 702.151a: "Reconfigure [cost]" represents two activated abilities, "[Cost]:
        # Attach this permanent to another target creature you control" and "[Cost]: Unattach
        # this permanent", which name the keyword, not equip.
        return f"Reconfigure {cost.get('mana', '')}"
    if ability.get("craft"):
        # CR 702.167a: "Craft with [materials] [cost]" means "[Cost], Exile this permanent,
        # Exile [materials] ...: Return this card to the battlefield transformed".
        return f"Craft {cost.get('mana', '')}"
    if ability.get("tap_keyword") == "Outlast":
        # CR 702.107a: "Outlast [cost]" means "[Cost], {T}: Put a +1/+1 counter on this
        # creature. Activate only as a sorcery."
        return f"Outlast {cost.get('mana', '')}"
    if ability.get("level_up"):
        # CR 702.87a: "Level up [cost]" means "[Cost]: Put a level counter on this permanent.
        # Activate only as a sorcery."
        return f"Level up {cost.get('mana', '')}"
    actions = [p["action"] for p in parts]
    if actions == ["Reveal", "ReturnToHand"] and parts[0].get("of") == "This":
        # CR 702.49a: "Ninjutsu [cost]" means "[Cost], Reveal this card from your hand,
        # Return an unblocked attacking creature you control to its owner's hand: ...".
        return f"Ninjutsu {cost.get('mana', '')}"
    instructions = cast(list[Json], ability.get("instructions", []))
    if ability.get("cycling") or (
        actions == ["Discard"] and parts[0].get("of") == "This"
    ):
        # CR 702.29a: "Cycling [cost]" means "[Cost], Discard this card: Draw a card."
        draws = [i["kind"] for i in instructions] == ["Draw"]
        return "Cycling" if draws and instructions[0].get("count") == 1 else None
    if ability.get("tap_keyword"):
        # Saddle N taps creatures as crew's cost does, and station taps one creature (CR 702.171a,
        # CR 702.184a); each line is named by its keyword.
        return cast(str, ability["tap_keyword"])
    if len(parts) == 1 and "total_power" in parts[0]:
        # CR 702.122a: "Crew N" means "Tap any number of other untapped creatures you control
        # with total power N or greater: This permanent becomes an artifact creature until end
        # of turn."
        return f"Crew {parts[0]['total_power']}"
    kinds = [i["kind"] for i in instructions]
    if (
        not parts
        and kinds == ["Attach"]
        and instructions[0].get("objects") == "This"
        and not ability.get("any_time")
    ):
        # CR 702.6a: "Equip [cost]" means "[Cost]: Attach this permanent to target creature
        # you control. Activate only as a sorcery."
        return f"Equip {cost.get('mana', '')}"
    if (
        actions == ["Exile"]
        and parts[0].get("of") == "This"
        and kinds == ["CreateCopies", "Modify", "ChangeRule", "Delay"]
    ):
        # CR 702.141a: "Encore [cost]" means "[Cost], Exile this card from your graveyard: For
        # each opponent, create a token that's a copy of this card ..."
        return f"Encore {cost.get('mana', '')}"
    if any("for_generic" in p or p.get("for_generic_x") for p in parts):
        # Waterbend {N} or {X}: each permanent tapped for it pays for {1}.
        return f"waterbend {cost.get('mana', '')}"
    return None


def loyalty_text(part: Json) -> str:
    """A loyalty cost as both oracles write it: "+1:", "0:", "-3:", and "-X:" for one whose
    number its controller announces."""
    if part.get("counted") is not None:
        return "-X:"
    amount = cast(int, part["amount"])
    return f"+{amount}:" if amount > 0 else f"{amount}:"


def rule_start(ability: Json, cost: Json, parts: list[Json]) -> tuple[str, str] | None:
    """How a loyalty or activated ability's text starts in XMage and in Oracle text: its cost,
    up to the colon, or a keyword and its cost, which has no colon. None for a cost that can't
    be written and for any other kind of ability."""
    if ability["kind"] == "Loyalty":
        # XMage writes a loyalty ability's cost as "+N", "0" or "-N" (CR 606.4), where
        # the Oracle text writes a minus sign.
        text = loyalty_text(parts[0])
        return text, text.replace("-", "\u2212")
    if ability["kind"] != "Activated":
        return None
    written = cost_text(ability, cost, parts)
    if written is None:
        return None
    # XMage's rule text starts with the keyword of an ability with a limit, as
    # "Boast &mdash; {1}:" and "Exhaust &mdash; waterbend {20}".
    oracle = limit_prefix(ability) + written
    return oracle.replace("\u2014", "&mdash;", 1), oracle


def equip_line(
    paragraphs: list[str], keyword: str, *, lone_quality: bool = False
) -> str | None:
    """The line of an equip ability among a card's Oracle `paragraphs`, "Equip {7}", or with
    its quality, "Equip legendary creature {3}" (CR 702.6c), which both oracles'
    descriptions repeat, on a card with several equip lines; None on a card with one, or
    where no one line has the cost. `keyword` is "Equip" and the cost. With `lone_quality`,
    also a card's only equip line when it has a quality, which XMage's rule text repeats.
    """
    lines = [
        p.split(" (")[0] for p in paragraphs if p.startswith(("Equip ", "Equip\u2014"))
    ]
    qualified = any(not line.startswith(("Equip {", "Equip\u2014")) for line in lines)
    if len(lines) < 2 and not (lone_quality and qualified):
        return None
    mana = keyword[len("Equip ") :]
    matching = [line for line in lines if line.endswith(" " + mana)]
    return matching[0] if len(matching) == 1 else None


# A paragraph that is a mana ability: a cost, a colon, then "Add".
MANA_PARAGRAPH: re.Pattern[str] = re.compile(r"[^:\"]*: Add ")


def nonmana_paragraphs(paragraphs: list[str]) -> list[str]:
    """The paragraphs a nonmana activated ability can be written in: without the mana
    abilities ("{T}: Add {W}."), which share a cost prefix such as "{T}:" with a nonmana
    ability (CR 605.1a)."""
    return [p for p in paragraphs if not MANA_PARAGRAPH.match(p)]
