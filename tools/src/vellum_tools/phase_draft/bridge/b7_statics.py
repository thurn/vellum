"""Read player rules, counter and token replacements, and type-changing layers."""

from __future__ import annotations

import re

from ...render_diff import Context, strip_reminder_text
from ..build import Ability, Build
from ..node import TYPES, Node, Unsupported, items, node_kind
from ..registry import (
    MODIFICATION_FOLDS,
    MODIFICATIONS,
    REPLACEMENTS,
    RULE_MODIFICATIONS,
    STATIC_MODES,
)
from ..statics import modification
from ..targets import filter_of
from .b7_conditions_state import subtype_filter

WHO = {"Controller": "You", "Opponents": "EachOpponent", "AllPlayers": "EachPlayer"}
CONTROLLER: dict[str | None, str] = {
    "You": "You",
    "Opponent": "EachOpponent",
    None: "EachPlayer",
}
DRAW_LIMIT: re.Pattern[str] = re.compile(
    r"Each (opponent|player) can't draw more than one card each turn\."
)
CAST_CAP: re.Pattern[str] = re.compile(
    r"(Each player|You) can't cast more than (one|two)"
    r"(?: (noncreature|non-[A-Za-z][A-Za-z-]*))? spells? each turn\."
    r"|([Yy]ou) can cast no more than two spells each turn\."
)
CAST_CAP_PLAYERS = {"Each player": "EachPlayer", "You": "You"}
SPELL_TYPES: dict[str, str] = {
    **TYPES,
    "Instant": "Types::INSTANT",
    "Sorcery": "Types::SORCERY",
}
COST_REDUCTION: re.Pattern[str] = re.compile(
    r"Activated abilities of (.+) cost \{([1-9])\} less to activate\."
    r"( This effect can't reduce the mana in that cost to less than one mana\.)?"
)
COUNTER_CHANGE: re.Pattern[str] = re.compile(
    r"If one or more (\+1/\+1 counters|counters) would be put "
    r"on (a creature you control|a permanent you control|a creature|"
    r"an artifact or creature you control), "
    r"(that many plus one|twice that many) (\+1/\+1 counters|of each of those kinds of counters)"
    r" are put on (?:it|that creature|that permanent) instead\."
)
EFFECT_COUNTER_DOUBLING = (
    "If an effect would put one or more counters on a permanent you control, "
    "it puts twice that many of those counters on that permanent instead."
)
COUNTER_FILTERS = {
    "a creature you control": "creature_you_control()",
    "a permanent you control": "Filter::Whose(&Players::You)",
    "a creature": "creature()",
    "an artifact or creature you control": (
        "Filter::All(&[Filter::Types(Types::ARTIFACT.union(Types::CREATURE)), yours()])"
    ),
}
TOKEN_DOUBLING: re.Pattern[str] = re.compile(
    r"If one or more tokens would be created( under your control)?, "
    r"twice that many of those tokens are created instead\."
)
LAND_TYPE_TEXT = {
    "Nonbasic lands are Mountains.": "Mountain",
    "Nonbasic lands are Islands.": "Island",
    "Enchanted land is a Swamp.": "Swamp",
    "Enchanted land is an Island.": "Island",
    "Enchanted land is a Mountain.": "Mountain",
}
LAND_TYPE_LIST: re.Pattern[str] = re.compile(r"Enchanted land is an? \w+, .+")


def reject(kind: str, field: str, value: object) -> Unsupported:
    return Unsupported(f"{kind}.{field}: unsupported {value!r}", f"{kind}.{field}")


def text_of(description: object) -> str:
    return (
        strip_reminder_text(description, Context(()))
        if isinstance(description, str)
        else ""
    )


def zones(node: Node, kind: str) -> None:
    for field in ("affected_zone", "effect_zone", "active_zones"):
        if (value := node.take(field)) not in (None, []):
            raise reject(kind, "zones", value)
    if (defining := node.take("characteristic_defining", False)) is not False:
        raise reject(kind, "zones", defining)


def affected(node: Node, kind: str) -> object:
    zones(node, kind)
    node.expect("modifications", [])
    return node.take("affected")


def mode(node: Node, key: str) -> Node:
    outer = Node(node.take("mode"), "mode")
    result = Node(outer.take(key), f"mode={key}")
    outer.finish()
    return result


def only_text(text: str, expected: str, kind: str) -> None:
    if text != expected:
        raise reject(kind, "description", text)


def player(value: object, kind: str) -> str:
    if value == {"type": "SelfRef"} or value == {"type": "You"}:
        return "You"
    if value == {"type": "Player"}:
        return "EachPlayer"
    for controller, who in CONTROLLER.items():
        if value == typed([], controller):
            return who
    raise reject(kind, "who", value)


def who_of(node: Node) -> str:
    who = node.take("who")
    if isinstance(who, str) and who in WHO:
        return WHO[who]
    raise reject(node.path, "who", who)


def typed(
    types: list[object],
    controller: str | None = None,
    properties: list[object] | None = None,
) -> dict[str, object]:
    return {
        "type": "Typed",
        "type_filters": types,
        "controller": controller,
        "properties": [] if properties is None else properties,
    }


def rule(who: str, what: str, when: str = "AsUsual") -> str:
    return (
        f"Ability::rule_change(&RuleChange {{ players: Players::{who}, "
        f"what: Governed::{what}, when: When::{when} }})"
    )


def player_rule(who: str, bit: str) -> Ability:
    return Ability(rule(who, f"Player(PlayerRules::{bit})"))


def look_at_top(node: Node, build: Build) -> Ability:
    kind = "static_abilities:MayLookAtTopOfLibrary"
    who = player(affected(node, kind), kind)
    if who != "You":
        raise reject(kind, "who", who)
    only_text(
        text_of(build.description),
        "You may look at the top card of your library any time.",
        kind,
    )
    return player_rule(who, "LOOK_AT_TOP_OF_LIBRARY")


def cant_gain_life(node: Node, build: Build) -> Ability:
    kind = "static_abilities:CantGainLife"
    who = player(affected(node, kind), kind)
    subject = {"You": "You", "EachOpponent": "Your opponents", "EachPlayer": "Players"}
    # Phase splits "Your life total can't change" into separate gain and loss nodes.
    only_text(text_of(build.description), f"{subject[who]} can't gain life.", kind)
    return player_rule(who, "CANT_GAIN_LIFE")


def draw_limit(node: Node, build: Build) -> Ability:
    restriction = mode(node, "PerTurnDrawLimit")
    who = who_of(restriction)
    restriction.expect("max", 1, required=True)
    restriction.finish()
    node.expect("affected", None)
    affected(node, restriction.path)
    text = text_of(build.description)
    match = DRAW_LIMIT.fullmatch(text)
    if (
        match is None
        or who != {"opponent": "EachOpponent", "player": "EachPlayer"}[match[1]]
    ):
        raise reject(restriction.path, "description", text)
    return player_rule(who, "ONE_DRAW_EACH_TURN")


def land_play(node: Node, build: Build, count: int, kind: str) -> Ability:
    value = affected(node, kind)
    who = (
        "You"
        if value is None and kind == "mode=AdditionalLandDrop"
        else player(value, kind)
    )
    text = text_of(build.description)
    if who == "You":
        lands = "an additional land" if count == 1 else "two additional lands"
        only_text(text, f"You may play {lands} on each of your turns.", kind)
    elif who == "EachPlayer" and count == 1:
        if text not in (
            "Each player may play an additional land on each of their turns.",
            "Each player may play an additional land during each of their turns.",
        ):
            raise reject(kind, "description", text)
    else:
        raise reject(kind, "who", who)
    return Ability(rule(who, f"ExtraLandPlays({count})"))


def additional_land(node: Node, build: Build) -> Ability:
    return land_play(node, build, 1, "static_abilities:MayPlayAdditionalLand")


def additional_land_drop(node: Node, build: Build) -> Ability:
    extra = mode(node, "AdditionalLandDrop")
    count = extra.take("count")
    extra.finish()
    if not isinstance(count, int) or isinstance(count, bool) or count not in (1, 2):
        raise reject(extra.path, "count", count)
    return land_play(node, build, count, extra.path)


def cast_cap(node: Node, build: Build) -> Ability:
    restriction = mode(node, "PerTurnCastLimit")
    who = who_of(restriction)
    limit = restriction.take("max")
    spells = restriction.take("spell_filter")
    restriction.finish()
    if not isinstance(limit, int) or isinstance(limit, bool) or limit not in (1, 2):
        raise reject(restriction.path, "max", limit)
    node.expect("affected", None)
    affected(node, restriction.path)
    text = text_of(build.description)
    match = CAST_CAP.fullmatch(text)
    if match is None:
        raise reject(restriction.path, "description", text)
    if match[4]:
        subject, count = "You", 2
    else:
        subject, count = match[1], 1 if match[2] == "one" else 2
    if who != CAST_CAP_PLAYERS[subject] or limit != count:
        raise reject(restriction.path, "description", text)
    qualifier = match[3]
    # The engine tracks all spells and a noncreature-spell flag. Card validation
    # rejects any other filter or a noncreature limit greater than one.
    if (
        qualifier == "noncreature"
        and spells == typed([{"Non": "Creature"}])
        and limit == 1
    ):
        filter_code = "Filter::Not(&Filter::Types(Types::CREATURE))"
    elif qualifier is None and spells is None:
        filter_code = "Filter::Any"
    else:
        raise reject(restriction.path, "spell_filter", spells)
    return Ability(
        rule(who, f"SpellCap {{ spells: {filter_code}, limit: {limit} }}", "Never")
    )


def cast_filter(value: object, text: str, who: str, build: Build, kind: str) -> str:
    for prefix, suffix, player_set in (
        ("", " spells can't be cast.", "EachPlayer"),
        ("You can't cast ", " spells.", "You"),
        ("Your opponents can't cast ", " spells.", "EachOpponent"),
        ("Players can't cast ", " spells.", "EachPlayer"),
    ):
        if (
            who != player_set
            or not text.startswith(prefix)
            or not text.endswith(suffix)
        ):
            continue
        name = text[len(prefix) : -len(suffix)]
        if name.capitalize() in SPELL_TYPES and value == typed([name.capitalize()]):
            return f"Filter::Types({SPELL_TYPES[name.capitalize()]})"
        if name.lower() == "permanent" and value == typed(["Permanent"]):
            return "Filter::Types(Types::PERMANENT)"
        if name.lower() == "noncreature" and value == typed([{"Non": "Creature"}]):
            return "Filter::Not(&Filter::Types(Types::CREATURE))"
        if value == typed([{"Subtype": name}]):
            return subtype_filter(name, f"{kind}.affected")
    prefix = {
        "EachPlayer": "Players can't cast spells",
        "EachOpponent": "Your opponents can't cast spells",
        "You": "You can't cast spells",
    }[who]
    match = re.fullmatch(
        re.escape(prefix) + r" with mana value (\d{1,3}) or less\.", text
    )
    if match is not None:
        limit = int(match[1])
        properties: list[object] = [
            {"type": "CmcLE", "value": {"type": "Fixed", "value": limit}}
        ]
        if value == typed([], properties=properties):
            return read_filter(value, build)
    raise reject(kind, "description", text)


def read_filter(value: object, build: Build) -> str:
    node = Node(value, "affected")
    node.expect("type", "Typed", required=True)
    result = filter_of(node, build)
    node.finish()
    return result


def cant_be_cast(node: Node, build: Build) -> Ability:
    restriction = mode(node, "CantBeCast")
    who = who_of(restriction)
    restriction.finish()
    value = affected(node, restriction.path)
    spells = cast_filter(
        value, text_of(build.description), who, build, restriction.path
    )
    return Ability(rule(who, f"CastSpells({spells})", "Never"))


def cast_timing(node: Node, build: Build) -> Ability:
    restriction = mode(node, "CantCastDuring")
    when = restriction.take("when")
    text = text_of(build.description)
    match when:
        case "DuringYourTurn":
            who, timing = "EachOpponent", "Never"
            expected = "Your opponents can't cast spells during your turn."
            condition = "Condition::TurnOf(Players::You)"
        case "NotDuringYourTurn":
            who, timing = "You", "Never"
            expected = "You can cast spells only during your turn."
            condition = "Condition::Not(&Condition::TurnOf(Players::You))"
        case "NotSorcerySpeed":
            who, timing = "EachOpponent", "OnlyAsSorcery"
            expected = (
                "Each opponent can cast spells only any time they could cast a sorcery."
            )
            condition = ""
        case _:
            raise reject(restriction.path, "when", when)
    actual = who_of(restriction)
    if actual != who:
        raise reject(restriction.path, "who", actual)
    restriction.finish()
    node.expect("affected", None)
    affected(node, restriction.path)
    only_text(text, expected, restriction.path)
    result = rule(who, "CastSpells(Filter::Any)", timing)
    if condition:
        result += f".only_if(&{condition})"
    return Ability(result)


def skip_draw(node: Node, build: Build) -> Ability:
    restriction = mode(node, "SkipStep")
    restriction.expect("step", "Draw", required=True)
    restriction.finish()
    if (value := affected(node, restriction.path)) != {"type": "SelfRef"}:
        raise reject(restriction.path, "affected", value)
    only_text(text_of(build.description), "Skip your draw step.", restriction.path)
    return Ability(rule("You", "TakeStep(TurnStep::Draw)", "Never"))


def cost_sources(value: object, build: Build, kind: str) -> tuple[str, str]:
    for controller, owner in ((None, ""), ("You", " you control")):
        for types, noun in (
            (["Creature"], "creature"),
            (["Artifact"], "artifact"),
            ([], ""),
        ):
            if noun and value == typed(list(types), controller):
                return noun + "s" + owner, read_filter(value, build)
            token = {"type": "Token"}
            if value == typed(list(types), controller, [token]) or (
                not noun and value == typed(["Token"], controller)
            ):
                prefix = f"{noun} " if noun else ""
                return prefix + "tokens" + owner, read_filter(
                    typed(list(types), controller, [token]), build
                )
    raise reject(kind, "affected", value)


def reduce_activation_cost(node: Node, build: Build) -> Ability:
    reduction = mode(node, "ReduceAbilityCost")
    reduction.expect("keyword", "activated", required=True)
    less = reduction.take("amount")
    reduction.finish()
    text = text_of(build.description)
    if (
        "{X}" in text
        or not isinstance(less, int)
        or isinstance(less, bool)
        or not 1 <= less <= 9
    ):
        raise reject(reduction.path, "amount", less)
    nouns, sources = cost_sources(affected(node, reduction.path), build, reduction.path)
    match = COST_REDUCTION.fullmatch(text)
    if match is None or match[1] != nouns or int(match[2]) != less:
        raise reject(reduction.path, "description", text)
    floor = int(match[3] is not None)
    return Ability(
        "Ability::rule_change(&RuleChange::ability_costs("
        "Players::EachPlayer, AbilityCost { "
        f"sources: AbilitySources::Matching({sources}), mana_abilities: true, "
        f"less: {less}, min_mana: {floor} }}))"
    )


def zone_ban(node: Node, build: Build, *, enter: bool) -> Ability:
    kind = "static_abilities:" + (
        "CantEnterBattlefieldFrom" if enter else "CantCastFrom"
    )
    value = affected(node, kind)
    types: list[object] = []
    if enter:
        types.append("Creature")
    graveyard = "ZoneSet::GRAVEYARD"
    for places in (["Graveyard"], ["Graveyard", "Library"], ["Library", "Graveyard"]):
        if value != typed(types, properties=[{"type": "InAnyZone", "zones": places}]):
            continue
        zone_code = graveyard
        names = "graveyards"
        if len(places) == 2:
            zone_code += ".union(ZoneSet::of(Zone::Library))"
            names += " and libraries" if enter else " or libraries"
        if enter:
            expected = f"Creature cards in {names} can't enter the battlefield."
            what = f"EnterFromZone {{ objects: creature(), from: {zone_code} }}"
        else:
            expected = f"Players can't cast spells from {names}."
            what = f"CastFromZone {{ zones: {zone_code}, spells: Filter::Any }}"
        only_text(text_of(build.description), expected, kind)
        return Ability(rule("EachPlayer", what, "Never"))
    raise reject(kind, "affected", value)


def no_hand_limit(node: Node, build: Build) -> Ability:
    kind = "static_abilities:NoMaximumHandSize"
    text = text_of(build.description)
    value = affected(node, kind)
    if value == {"type": "Player"} and text == "Players have no maximum hand size.":
        who = "EachPlayer"
    elif (
        value in (None, {"type": "Player"}, {"type": "You"}, typed([], "You"))
        and text == "You have no maximum hand size."
    ):
        who = "You"
    else:
        raise reject(kind, "description", text)
    return player_rule(who, "NO_MAXIMUM_HAND_SIZE")


def replacement_text(node: Node) -> str:
    node.expect("mode", {"type": "Mandatory"}, required=True)
    for field in ("valid_card", "condition", "execute"):
        node.expect(field, None)
    return text_of(node.take("description"))


def counter_change(node: Node, build: Build) -> Ability:
    change = Node(node.take("quantity_modification"), "quantity_modification")
    tag = change.take("type")
    kind = node_kind("quantity_modification", tag)
    if tag == "Plus" and type(value := change.take("value")) is int and value == 1:
        rewrite, words = "Rewrite::Plus(1)", "that many plus one"
    elif tag == "Double":
        rewrite, words = "Rewrite::Multiply(2)", "twice that many"
    else:
        raise Unsupported(f"unsupported counter rewrite {tag!r}", kind)
    change.finish()
    text = replacement_text(node)
    if tag == "Double" and text == EFFECT_COUNTER_DOUBLING:
        filters, counter, effects_only = "Filter::Whose(&Players::You)", "None", "true"
    else:
        match = COUNTER_CHANGE.fullmatch(text)
        if match is None:
            raise reject(kind, "valid_card", text)
        plus_one = match[1] == "+1/+1 counters"
        if match[3] != words or plus_one != (match[4] == "+1/+1 counters"):
            raise reject(kind, "valid_card", text)
        filters = COUNTER_FILTERS[match[2]]
        counter = "Some(CounterKind::PlusOne)" if plus_one else "None"
        effects_only = "false"
    return Ability(
        f"Ability::replacing(&Replacement::counters_put(&{filters}, "
        f"{counter}, {effects_only}, {rewrite}))"
    )


def double_tokens(node: Node, build: Build) -> Ability:
    kind = "quantity_modification:Double"
    text = replacement_text(node)
    node.expect("quantity_modification", {"type": "Double"}, required=True)
    owner = node.take("token_owner_scope")
    match = TOKEN_DOUBLING.fullmatch(text)
    if match is None or owner != ("You" if match[1] else None):
        raise reject(kind, "token_owner_scope", owner)
    who = "You" if owner == "You" else "EachPlayer"
    return Ability(
        f"Ability::replacing(&Replacement::tokens_created(Players::{who}, Rewrite::Multiply(2)))"
    )


def remove_type(node: Node, build: Build) -> str:
    node.expect("core_type", "Creature", required=True)
    return "Modification::RemoveTypes(Types::CREATURE)"


def set_land_type(node: Node, build: Build) -> str:
    kind = "modifications:SetBasicLandType"
    land = node.take("land_type")
    text = text_of(build.description)
    if LAND_TYPE_LIST.fullmatch(text):
        raise reject(kind, "list", text)
    if not isinstance(land, str) or LAND_TYPE_TEXT.get(text) != land:
        raise reject(kind, "description", text)
    return f"Modification::SetLandTypes(BasicLandTypes::{land.upper()})"


def only_land_type(parts: list[str], description: str) -> list[str]:
    if len(parts) != 1 and any(
        part.startswith("Modification::SetLandTypes(") for part in parts
    ):
        raise reject("modifications:SetBasicLandType", "list", description)
    return parts


def land_type_layer(node: Node, build: Build) -> Ability:
    """The generic Continuous reader treats a Typed affected node as a target."""
    kind = "modifications:SetBasicLandType"
    zones(node, kind)
    parts = items(node.take("modifications"))
    part = modification(parts[0], build)
    value = node.take("affected")
    text = text_of(build.description)
    if text.startswith("Nonbasic lands are ") and value == typed(
        ["Land"], properties=[{"type": "NotSupertype", "value": "Basic"}]
    ):
        objects = f"permanents({read_filter(value, build)})"
    elif text.startswith("Enchanted land is ") and value == typed(
        ["Land"], properties=[{"type": "EnchantedBy"}]
    ):
        objects = "Objects::AttachedTo"
    else:
        raise reject(kind, "affected", value)
    return Ability(
        "Ability::static_ability(&LayerSpec { "
        f"affected: {objects}, condition: None, modifications: &[{part}] }})"
    )


STATIC_MODES.register("MayLookAtTopOfLibrary", look_at_top)
STATIC_MODES.register("CantGainLife", cant_gain_life)
STATIC_MODES.register("PerTurnDrawLimit", draw_limit)
STATIC_MODES.register("MayPlayAdditionalLand", additional_land)
STATIC_MODES.register("AdditionalLandDrop", additional_land_drop)
STATIC_MODES.register("PerTurnCastLimit", cast_cap)
STATIC_MODES.register("CantBeCast", cant_be_cast)
STATIC_MODES.register("CantCastDuring", cast_timing)
STATIC_MODES.register("SkipStep", skip_draw)
STATIC_MODES.register("ReduceAbilityCost", reduce_activation_cost)
STATIC_MODES.register("CantCastFrom", lambda n, b: zone_ban(n, b, enter=False))
STATIC_MODES.register(
    "CantEnterBattlefieldFrom", lambda n, b: zone_ban(n, b, enter=True)
)
STATIC_MODES.register("NoMaximumHandSize", no_hand_limit)
REPLACEMENTS.register("AddCounter", counter_change)
REPLACEMENTS.register("CreateToken", double_tokens)
MODIFICATIONS.register("RemoveType", remove_type)
MODIFICATIONS.register("SetBasicLandType", set_land_type)
MODIFICATION_FOLDS.add(only_land_type)
RULE_MODIFICATIONS.register("SetBasicLandType", land_type_layer)
