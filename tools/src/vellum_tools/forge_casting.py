"""How the Forge exporter names the casting options a cast pays."""

from __future__ import annotations

import re
from typing import cast

from .casting_facts import (
    GRANTED_HARMONIZE,
    GRANTED_MAYHEM,
    GRANTED_RETRACE,
    UNLISTED_WAY,
)
from .card_facts import Cards, ESCAPE, FREE, Unsupported, setup_face
from .given_costs import UNNAMED, given_keyed, printed_beside_given

# What Forge calls each way to cast that a rule or an effect gives, by a Cast's `costs`. It names
# a keyword an effect grants as it names a printed one.
GRANTED_KEYWORDS: dict[int, str] = {
    FREE: "WithoutManaCost",
    ESCAPE: "Escape",
    GRANTED_MAYHEM: "Mayhem",
    GRANTED_HARMONIZE: "Harmonize",
    GRANTED_RETRACE: "Retrace",
}


def placed_face(permanent: dict[str, object]) -> int:
    """The face of a setup permanent that Forge's GameState can place. A GameState line names
    a token by the script of the card that makes it, not by its characteristics, so a token
    that the scenario starts with cannot be placed."""
    if permanent.get("token"):
        raise Unsupported(f"{permanent['card']} starting on the battlefield as a token")
    return setup_face(permanent)


def melded(cards: Cards, card: str) -> str:
    """What a GameState line adds for a permanent that starts melded. Forge finds the melded
    card's name on the card that melds, and places that card's own front face unless the line
    says otherwise. The line also names the other card, which leaves the battlefield with it.
    """
    if cards.shapes.get(card) != "Melded":
        return ""
    others = [
        name
        for name, shape in cards.shapes.items()
        if shape == "Meld" and cards.instruction(name, "Meld") is None
    ]
    if len(others) != 1:
        raise Unsupported(f"{card} starting melded from cards the scenario leaves out")
    # GameState reads a caret as the comma of the other card's name.
    return f"|Meld:{others[0].replace(',', '^')}"


def casting_option(cards: Cards, card: str, costs: int, face: int = 0) -> str:
    """The casting option(s) a Cast's `costs` pays, as the text that names them in Forge:
    its keyword, which is an alternative cost's name and an optional cost's type there.
    Multiple distinct kickers are named `Kicker1`, `Kicker2`, or `Kicker1,Kicker2` in face
    order."""
    if (given := given_keyed(cards, card, costs)) is not None:
        if given[0] not in UNNAMED:
            return given[0]
        if costs & ~UNLISTED_WAY:
            raise Unsupported(f"a cost given to {card} with another cost")
        # Forge names no alternative cost for it, as it names none for Force of Will's.
        return "Alternative"
    if costs in GRANTED_KEYWORDS:
        return GRANTED_KEYWORDS[costs]
    all_options = cards.casting(card, face, costs)
    selected = [o for o in all_options if costs & (1 << cast(int, o["bit"]))]
    known_mask = sum(1 << cast(int, o["bit"]) for o in selected)
    if not selected or known_mask != costs:
        raise Unsupported("paying more than one casting option, or one not described")
    if len(selected) > 1 and any(o["alternative"] for o in selected):
        raise Unsupported("paying more than one casting option, or one not described")
    listed = len(cards.casting(card, face))
    if any(
        o["keyword"] == "Offspring" and cast(int, o["bit"]) >= listed for o in selected
    ):
        # The harness answers one keyword cost for each cast, and orders no two triggers of a
        # permanent that Forge gave offspring twice.
        raise Unsupported(f"an offspring given to {card}")
    if len([o for o in selected if o["keyword"] in ("Casualty", "Conspire")]) > 1:
        # The harness answers one keyword cost for each cast.
        raise Unsupported("paying more than one casualty or conspire")
    kicker_bits = [cast(int, o["bit"]) for o in all_options if o["keyword"] == "Kicker"]
    names: list[str] = []
    for o in selected:
        keyword = cast(str, o["keyword"])
        if keyword == "Kicker" and len(kicker_bits) > 1:
            index = kicker_bits.index(cast(int, o["bit"])) + 1
            names.append(f"Kicker{index}")
        elif keyword == "Additional":
            # "You may waterbend {4}": Forge's optional cost with no keyword of its own.
            names.append("Generic")
        elif keyword == "AdditionalForFlash":
            # "If you pay {2} more to cast it": Forge's optional cost is named for what it buys.
            names.append("Flash")
        elif o.get("conditional", False):
            names.append("ConditionalAlternative")
        else:
            names.append(keyword)
    return ",".join(names)


def cast_cost(
    cards: Cards, card: str, costs: int, name: str, face: int = 0
) -> dict[str, object]:
    """What a cast step says of its casting option `name`. The mana of a keyword cost tells one
    that a rule gives the spell from the same keyword's cost that the card prints."""
    given = given_keyed(cards, card, costs)
    mana = (
        given[1]
        if given is not None
        else printed_beside_given(cards, card, costs, face)
    )
    if (
        given is not None
        and given[0] in ("BeamMeUp", "Blitz", "Escape")
        and not given[1]
    ):
        # It is given for the mana cost of the face cast, which its facts leave empty.
        mana = cards.mana_costs.get(cards.cast_face(card, face))
    step: dict[str, object] = {"cost": name}
    if mana is not None:
        step["given_mana"] = mana
    return step


def splices_onto_cast(
    steps: list[dict[str, object]], action: dict[str, object], purpose: object
) -> bool:
    """Whether `action` is a pick of a card to splice onto the spell the last step cast
    (CR 702.47a): Forge asks which cards to splice as the spell is cast, all at once, so the
    picks go on the cast step, and Done adds nothing. A madness answer (CR 702.35a) is not
    folded: Vellum asks it as the discard happens with its trigger resolved, and Forge asks as
    the trigger resolves, so `forge.py` resolves the trigger before the answer unless the script
    already does (`resolves`)."""
    if (
        purpose != "splice"
        or action["action"] != "Answer"
        or not steps
        or steps[-1]["op"] != "cast"
    ):
        return False
    card = cast("dict[str, object]", action["pick"]).get("card")
    if card is not None:
        cast("list[object]", steps[-1].setdefault("splice", [])).append(card)
    return True


def resolves(steps: list[dict[str, object]]) -> bool:
    """Whether the last step resolves the top of the stack: a "resolve", or a player's pass
    of priority, which Forge's other players follow with their own."""
    last = next((s for s in reversed(steps) if s["op"] != "assert"), None)
    if last is None:
        return False
    if last["op"] == "resolve":
        return True
    return (
        last["op"] == "answer"
        and last.get("purpose") == "priority"
        and cast("dict[str, object]", last["pick"])["pick"] == "Pass"
    )


def refuse_sacrifice_x_cast(step: dict[str, object], cards: Cards) -> None:
    """Refuses a cast whose sacrifice additional cost sets X from the sacrificed permanent's
    mana value: Forge asks for X before paying that sacrifice cost."""
    if step["op"] == "cast" and re.search(
        r"sacrifice [^.\n]*with mana value X",
        cards.oracle.get(cast(str, step["card"]), ""),
        re.I,
    ):
        raise Unsupported("a spell whose sacrifice cost sets X from its mana value")
