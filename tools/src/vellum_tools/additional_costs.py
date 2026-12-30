"""What a face's additional cost to cast makes its caster choose, for the oracle scripts."""

from typing import cast

from .card_facts import Cards, Json
from .casting_facts import (
    EXILES_FROM_GRAVEYARD,
    OPTIONAL_SACRIFICE_MANY,
    SACRIFICES_ANY_NUMBER,
)


def taps_any_number(cards: Cards, card: str, face: int = 0) -> bool:
    """Whether an additional cost of the face taps as many permanents as its caster likes ("tap
    any number of untapped creatures you control")."""
    faces = cards.faces.get(card, [])
    return 0 <= face < len(faces) and any(
        part.get("action") == "Tap" and part.get("at_least") is not None
        for part in cast(list[Json], faces[face].get("additional_cost", []))
    )


def sacrifices_any_number(cards: Cards, card: str, face: int = 0) -> bool:
    """Whether an additional cost of the face sacrifices as many permanents as its caster likes
    ("sacrifice any number of creatures"), including an optional casting cost.
    """
    faces = cards.faces.get(card, [])
    return (
        0 <= face < len(faces)
        and any(
            part.get("action") == "Sacrifice" and part.get("at_least") is not None
            for part in cast(list[Json], faces[face].get("additional_cost", []))
        )
    ) or any(
        option.get("keyword") in (SACRIFICES_ANY_NUMBER, OPTIONAL_SACRIFICE_MANY)
        for each in faces
        for option in cast(list[Json], each.get("casting", []))
    )


def taps_as_cost(cards: Cards, card: str, face: int = 0) -> bool:
    """Whether an additional cost of the face taps permanents its caster chooses ("tap two
    untapped creatures and/or lands you control")."""
    faces = cards.faces.get(card, [])
    return 0 <= face < len(faces) and any(
        part.get("action") == "Tap"
        for part in cast(list[Json], faces[face].get("additional_cost", []))
    )


def replicate_taps(cards: Cards, card: str, face: int = 0) -> int:
    """How many permanents its caster taps for one payment of the face's replicate cost
    ("Replicate—Tap an untapped Dalek you control"), or 0 where replicate costs something else.
    """
    return sum(
        cast(int, part.get("count", 1))
        for option in cards.casting(card, face)
        if option["keyword"] == "Replicate"
        for part in cast(
            list[Json], cast(Json, option.get("cost") or {}).get("parts", [])
        )
        if part.get("action") == "Tap" and part.get("of") == "Chosen"
    )


def exiles_any_number_from_graveyard(cards: Cards, card: str) -> bool:
    """Whether the front face's caster may exile as many cards from their graveyard as they like for
    a lower cost (`CastingOption::ReducingExileFromGraveyard`)."""
    faces = cards.faces.get(card, [])
    return bool(faces) and any(
        option.get("keyword") == EXILES_FROM_GRAVEYARD
        for option in cast(list[Json], faces[0].get("casting", []))
    )


def beholds_and_exiles(cards: Cards, card: str, face: int = 0) -> bool:
    """Whether an additional cost of the face exiles what it beholds ("behold an Elf and exile
    it")."""
    faces = cards.faces.get(card, [])
    return 0 <= face < len(faces) and any(
        part.get("action") == "BeholdAndExile"
        for part in cast(list[Json], faces[face].get("additional_cost", []))
    )


BEHOLDS_SEVERAL = ("BeholdMany", "BeholdManyOfType")


def beholds_several(cards: Cards, card: str) -> bool:
    """Whether a cost of the card beholds several objects ("behold three Elementals")."""
    faces = cards.faces.get(card, [])
    options = [
        cast(Json, option.get("cost") or {})
        for face in faces
        for option in cast(list[Json], face.get("casting", []))
    ]
    parts = [cast(list[Json], option.get("parts", [])) for option in options]
    parts += [cast(list[Json], face.get("additional_cost", [])) for face in faces]
    return any(part.get("action") in BEHOLDS_SEVERAL for each in parts for part in each)


def escape_exiles_permanent(cards: Cards, card: str, face: int, costs: int) -> bool:
    """Whether the cast pays an escape cost that also exiles a permanent its caster chooses, as
    "Exile a land you control" does. Its picks have the purpose "exile-cost" and those of the
    other cards, from the graveyard, "exile-other-cost"."""
    return any(
        option["keyword"] == "Escape"
        and costs & (1 << cast(int, option["bit"]))
        and any(
            part.get("action") == "Exile" and part.get("zone") == "Battlefield"
            for part in cast(
                list[Json], cast(Json, option.get("cost") or {}).get("parts", [])
            )
        )
        for option in cards.casting(card, face)
    )


def add_cost_picks(step: Json, cards: Cards, card: str, face: int, costs: int) -> None:
    """Give Forge's cast `step` an empty list for each cost whose objects its caster chooses. The
    picks of `forge_payment.record_payment_pick` join it, and it stays empty where Vellum asks
    nothing."""
    if taps_as_cost(cards, card, face):
        step["tap-chosen"] = []
    if replicate_taps(cards, card, face):
        step["tap-cost"] = []
    if beholds_and_exiles(cards, card, face):
        step["behold"] = []
    if escape_exiles_permanent(cards, card, face, costs):
        step["escape-permanent"] = []
    chosen_exile = any(
        costs & (1 << cast(int, option["bit"]))
        and any(
            part.get("action") == "Exile"
            and part.get("of") == "Chosen"
            and part.get("zone") == "Hand"
            for part in cast(
                list[Json], cast(Json, option.get("cost") or {}).get("parts", [])
            )
        )
        for option in cards.casting(card, face)
    )
    if chosen_exile or exiles_any_number_from_graveyard(cards, card):
        step["exile-cost"] = []
