"""How both oracle exporters identify an activated ability by its keyword and cost."""

from __future__ import annotations

from typing import cast

Json = dict[str, object]


def alternate_crew_power(parts: list[Json]) -> int | None:
    """Crew N has the usual tap cost first, even with a second way to pay."""
    if len(parts) != 1 or parts[0].get("action") != "OneOf":
        return None
    choices = cast(list[Json], parts[0].get("one_of", []))
    if len(choices) != 2:
        return None
    first = cast(list[Json], choices[0].get("parts", []))
    if len(first) != 1 or first[0].get("action") != "Tap":
        return None
    return cast(int | None, first[0].get("total_power"))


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
    if ability.get("mana_keyword"):
        # CR 702.53a, 702.65a, 702.67a, 702.71a: "Transmute [cost]", "Aura swap [cost]",
        # "Fortify [cost]" and "Transfigure [cost]" are activated abilities whose costs also
        # discard or sacrifice their own object, which the keyword's line leaves out.
        return f"{ability['mana_keyword']} {cost.get('mana', '')}"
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
    if (power := alternate_crew_power(parts)) is not None:
        return f"Crew {power}"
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
        # "Its encore cost is equal to its mana cost" lists that cost before the exile.
        actions in (["Exile"], ["ItsManaCost", "Exile"])
        and parts[-1].get("of") == "This"
        and kinds == ["CreateCopies", "Modify", "ChangeRule", "Delay"]
    ):
        # CR 702.141a: "Encore [cost]" means "[Cost], Exile this card from your graveyard: For
        # each opponent, create a token that's a copy of this card ..."
        return f"Encore {cost.get('mana', '')}"
    if any("for_generic" in p or p.get("for_generic_x") for p in parts):
        # Waterbend {N} or {X}: each permanent tapped for it pays for {1}.
        return f"waterbend {cost.get('mana', '')}"
    return None
