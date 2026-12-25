"""Translate equivalent Phase spellings to the shapes used by the readers.

A keyword and its expansion, or a trigger and its nested spell, can both use
the same node. Convert them before matching those pairs. Preserve unfamiliar
fields for the readers to reject, including extra fields inside wrappers.
"""

from __future__ import annotations

from typing import cast

from .. import clause_text, render_diff
from . import expansions
from .keywords_params import SPELL
from .node import Json, tag

YOU: Json = {"type": "Controller"}
ONE: Json = {"type": "Fixed", "value": 1}
STACK: Json = {"type": "InZone", "zone": "Stack"}


def wrapped(value: object, kind: str, key: str) -> bool:
    return (
        tag(value) == kind and isinstance(value, dict) and set(value) == {"type", key}
    )


def combat_roles(filters: object) -> Json | None:
    """Join the two forms of the same creature filter before reading its roles.

    The combat reader emits both roles for Attacking and nothing for Blocking.
    If they reach it as separate alternatives, the second matches any creature.
    """
    if not isinstance(filters, list) or len(filters) != 2:
        return None
    first, second = cast(list[object], filters)
    if not isinstance(first, dict) or not isinstance(second, dict):
        return None
    left, right = cast(Json, first).copy(), cast(Json, second).copy()
    attack = left.pop("properties", None)
    block = right.pop("properties", None)
    if left != right or left.get("type") != "Typed":
        return None
    if not isinstance(attack, list) or not isinstance(block, list):
        return None
    attacking, blocking = {"type": "Attacking"}, {"type": "Blocking"}
    common = [prop for prop in cast(list[object], attack) if prop != attacking]
    if len(common) + 1 != len(attack) or blocking not in block:
        return None
    other = cast(list[object], block).copy()
    other.remove(blocking)
    if common != other:
        return None
    return {**left, "properties": [attacking, blocking, *common]}


def target(node: Json) -> Json:
    kind = node.get("type")
    if kind == "Or" and set(node) == {"type", "filters"}:
        combined = combat_roles(node["filters"])
        if combined is not None:
            return combined
    if kind == "Typed":
        properties = node.get("properties")
        types = node.get("type_filters")
        if (
            isinstance(properties, list)
            and isinstance(types, list)
            and {"type": "NonToken"} in properties
        ):
            cast(list[object], properties).remove({"type": "NonToken"})
            cast(list[object], types).append({"Non": {"Subtype": "Token"}})
    if node == {"type": "ColorCount", "comparator": "GE", "count": 2}:
        return {"type": "Multicolored"}
    if node == {"type": "StackSpell"}:
        return {
            "type": "Typed",
            "controller": None,
            "type_filters": ["Card"],
            "properties": [STACK],
        }
    if kind == "And" and set(node) == {"type", "filters"}:
        filters = node["filters"]
        if (
            isinstance(filters, list)
            and len(filters) == 2
            and filters[0] == target({"type": "StackSpell"})
        ):
            member = cast(list[object], filters)[1]
            if (
                isinstance(member, dict)
                and tag(member) == "Typed"
                and isinstance(member.get("properties"), list)
            ):
                return {
                    **cast(Json, member),
                    "properties": [STACK, *cast(list[object], member["properties"])],
                }
    comparator = node.get("comparator")
    if comparator in ("GE", "LE", "EQ"):
        if kind == "Cmc":
            del node["comparator"]
            node["type"] = f"Cmc{comparator}"
        elif (
            kind == "PtComparison"
            and node.get("scope") == "Current"
            and node.get("stat") in ("Power", "Toughness")
        ):
            del node["scope"], node["comparator"]
            node["type"] = f"{node.pop('stat')}{comparator}"
        elif (
            kind == "Counters"
            and comparator == "GE"
            and wrapped(node.get("counters"), "OfType", "data")
            and "counter_type" not in node
        ):
            node["counter_type"] = cast(Json, node.pop("counters"))["data"]
            node["type"] = "CountersGE"
            del node["comparator"]
    return node


def quantity(node: Json) -> None:
    kind = node.get("type")
    if node == {
        "type": "ZoneChangeCountThisTurn",
        "from": "Battlefield",
        "to": "Graveyard",
        "filter": {
            "type": "Typed",
            "type_filters": ["Creature"],
            "controller": None,
            "properties": [],
        },
    }:
        node.clear()
        node["type"] = "CreaturesDiedThisTurn"
    if node == {"type": "LifeGained", "basis": YOU}:
        del node["basis"]
        node["type"] = "LifeGainedThisTurn"
    if node == {"type": "LifeLost", "player": {"type": "Opponent", "aggregate": "Sum"}}:
        del node["player"]
        node["type"] = "OpponentLifeLostThisTurn"
    if node == {
        "type": "DistinctCardTypes",
        "source": {"type": "Zone", "zone": "Graveyard", "scope": "Controller"},
    }:
        node.pop("source")
        node.update(
            type="DistinctCardTypesInZone", zone="Graveyard", scope="Controller"
        )
    if kind in ("GraveyardSize", "HandSize") and node.get("player") == YOU:
        del node["player"]
    if kind == "CountersOn" and node.get("scope") == {"type": "Source"}:
        node["type"] = "CountersOnSelf"
        del node["scope"]
    if (
        kind == "PropertyAggregate"
        and wrapped(node.get("source"), "Objects", "filter")
        and "filter" not in node
    ):
        node["type"] = "Aggregate"
        node["filter"] = cast(Json, node.pop("source"))["filter"]


def effect(node: Json) -> None:
    kind = node.get("type")
    if kind == "SearchLibrary" and wrapped(node.get("count"), "UpTo", "max"):
        maximum = cast(Json, node["count"])["max"]
        if (
            isinstance(maximum, dict)
            and tag(maximum) == "Fixed"
            and maximum.get("value") in (2, 3, 4, 5)
        ):
            node["count"] = maximum
    if kind == "Transform" and node.get("scope") == {"type": "Single"}:
        del node["scope"]
    if (
        kind == "RemoveCounter"
        and node.get("selection") == "SingleObject"
        and wrapped(node.get("counter_type"), "OfType", "data")
    ):
        node["counter_type"] = cast(Json, node["counter_type"])["data"]
        del node["selection"]
    if kind == "Connive" and node.get("count") == ONE:
        node["count"] = 1
    if kind == "SetTapState":
        for action in ("Tap", "Untap"):
            for scope, suffix in (("Single", ""), ("All", "All")):
                if node.get("scope") == {"type": scope} and node.get("state") == {
                    "type": action
                }:
                    node["type"] = action + suffix
                    del node["scope"], node["state"]
                    return
    if kind == "PutAtLibraryPosition" and node.get("count") == ONE:
        del node["count"]
    if kind == "PreventDamage" and node.get("recipient_scope") == {"type": "Single"}:
        del node["recipient_scope"]
    if kind == "GrantCastingPermission" and node.get("target") == {
        "type": "TrackedSet",
        "id": 0,
    }:
        # The permission reader requires the preceding link to exile the
        # cards from the top of the library.
        node["target"] = {"type": "Any"}
    if kind == "ExileTop" and node.get("position") == {"type": "Top"}:
        del node["position"]
    if kind == "CopyTokenOf" and node.get("owner") == YOU:
        del node["owner"]
    if kind == "PayCost" and node.get("payer") == YOU:
        del node["payer"]
    if kind == "Dig" and node.get("player") == YOU:
        del node["player"]
        for field in ("enter_tapped", "enters_attacking"):
            if node.get(field) is False:
                del node[field]
    if (
        kind == "ChangeZone"
        and node.get("origin") == "Graveyard"
        and node.get("destination") == "Hand"
    ):
        subject = node.get("target")
        if isinstance(subject, dict) and {
            "type": "InZone",
            "zone": "Graveyard",
        } in cast(list[object], subject.get("properties", [])):
            del node["origin"]
    if kind == "EffectOutcome" and node.get("signal") == "OptionalEffectPerformed":
        node["type"] = "IfYouDo"
        del node["signal"]


def ability(node: Json) -> None:
    # The bridge module is imported when a translation runs, as it imports this package.
    from .bridge.b15_counter_cost import is_loyalty_x

    body = node.get("effect")
    if not isinstance(body, dict):
        return
    code = cast(Json, body)
    kind = code.get("type")
    cost = node.get("cost")
    # Phase spells out the default timing of a loyalty ability (CR 606.3).
    # Cost::loyalty already enforces it. A separate restriction would also
    # prevent effects that let the player activate it at instant speed.
    if (
        node.get("kind") == "Activated"
        and (tag(cost) == "Loyalty" or is_loyalty_x(cost))
        and node.get("activation_restrictions") == [{"type": "AsSorcery"}]
    ):
        del node["activation_restrictions"]
    if node.get("activation_zone") == "Graveyard" and isinstance(cost, dict):
        parts = cost.get("costs") if tag(cost) == "Composite" else [cost]
        if (
            isinstance(parts, list)
            and {
                "type": "Exile",
                "count": 1,
                "zone": "Graveyard",
                "filter": {"type": "SelfRef"},
            }
            in parts
        ):
            # The cost reader sets the activation zone for this cost.
            if node.get("description"):
                del node["activation_zone"]
    if node.get("target_choice_timing") == "Resolution":
        subject = code.get("target")
        if (
            (kind == "ChangeZone" and code.get("origin") == "Hand")
            or subject == {"type": "SelfRef"}
            or (
                isinstance(subject, dict)
                and subject.get("properties")
                in ([{"type": "EnchantedBy"}], [{"type": "EquippedBy"}])
            )
        ):
            del node["target_choice_timing"]
    if (
        node.get("activation_zone") == "Graveyard"
        and node.get("kind") == "Activated"
        and "return this card from your graveyard to your hand"
        in str(node.get("description")).lower()
        and code
        == {
            "type": "ChangeZone",
            "origin": "Graveyard",
            "destination": "Hand",
            "target": {"type": "SelfRef"},
            "owner_library": False,
            "enter_transformed": False,
            "enter_tapped": False,
            "enters_attacking": False,
        }
    ):
        del node["activation_zone"]
        node["effect"] = {"type": "Bounce", "target": {"type": "SelfRef"}}
    if kind == "RevealHand" and code.get("reveal") is True:
        child = node.get("sub_ability")
        if isinstance(child, dict) and child.get("effect") == {
            "type": "DiscardCard",
            "count": 1,
            "target": {"type": "ParentTarget"},
        }:
            # The hand reader checks the choice and the identity of the
            # discarding player against the whole printed instruction.
            child["effect"] = {
                "type": "Discard",
                "count": ONE,
                "target": {"type": "Player"},
            }
    if node.get("is_mana_ability") is True and kind == "Mana":
        del node["is_mana_ability"]
    if node.get("sub_link") == "SequentialSibling":
        del node["sub_link"]
    # The group number only binds a choice to later references. A reference
    # (DeclaredPlayer, for example) still needs its own reader.
    if type(node.get("declares_chosen_group")) is int:
        del node["declares_chosen_group"]
    if (
        node.get("ability_tag") == {"type": "Cycling"}
        and node.get("activation_zone") == "Hand"
        and node.get("consumes_source") is True
    ):
        del node["ability_tag"], node["consumes_source"]
        if kind == "Draw" and code.get("target") == YOU:
            del code["target"]
        if kind == "SearchLibrary":
            shuffle = {**SPELL, "effect": {"type": "Shuffle", "target": YOU}}
            if node.get("sub_ability") == {
                **SPELL,
                "effect": {
                    "type": "ChangeZone",
                    "origin": "Library",
                    "destination": "Hand",
                    "target": {"type": "Any"},
                    "owner_library": False,
                    "enter_transformed": False,
                    "enter_tapped": False,
                    "enters_attacking": False,
                },
                "sub_ability": shuffle,
            }:
                node["sub_ability"] = shuffle
    unless = node.get("unless_pay")
    if (
        kind == "Counter"
        and isinstance(unless, dict)
        and set(unless) == {"cost", "payer"}
        and unless["payer"] == {"type": "ParentTargetController"}
        and "unless_payment" not in code
    ):
        payment = unless["cost"]
        if wrapped(payment, "Mana", "cost"):
            code["unless_payment"] = {**cast(Json, payment), "type": "Fixed"}
            del node["unless_pay"]
    # Readers that compare a keyword's entire expansion expect this flag.
    # A timing restriction is still read separately.
    node.setdefault("sorcery_speed", False)


def keyword(node: Json) -> None:
    for key in ("Cycling", "Morph", "Echo", "Buyback", "Embalm", "Eternalize", "Blitz"):
        if wrapped(node.get(key), "Mana", "data"):
            node[key] = cast(Json, node[key])["data"]
    if wrapped(node.get("Firebending"), "Fixed", "value"):
        node["Firebending"] = cast(Json, node["Firebending"])["value"]
    if wrapped(node.get("Bloodthirst"), "Fixed", "data"):
        node["Bloodthirst"] = cast(Json, node["Bloodthirst"])["data"]
    escape = node.get("Escape")
    if wrapped(escape, "NonMana", "data"):
        data = cast(Json, escape)["data"]
        if wrapped(data, "Composite", "costs"):
            costs = cast(Json, data)["costs"]
            if isinstance(costs, list) and len(costs) == 2:
                mana, exile = cast(list[object], costs)
                if (
                    wrapped(mana, "Mana", "cost")
                    and isinstance(exile, dict)
                    and exile
                    == {
                        "type": "Exile",
                        "count": exile.get("count"),
                        "zone": "Graveyard",
                        "filter": {
                            "type": "Typed",
                            "type_filters": ["Card"],
                            "controller": "You",
                            "properties": [
                                {"type": "Another"},
                                {"type": "InZone", "zone": "Graveyard"},
                            ],
                        },
                    }
                ):
                    node["Escape"] = {
                        "cost": cast(Json, mana)["cost"],
                        "exile_count": exile["count"],
                    }
    crew = node.get("Crew")
    if (
        isinstance(crew, dict)
        and set(crew) == {"power", "once_per_turn"}
        and crew["once_per_turn"] is None
    ):
        node["Crew"] = crew["power"]


def trigger(node: Json, index: int, face: object) -> None:
    mode = node.get("mode")
    text = str(node.get("description"))
    subject = node.get("valid_target")
    execute = node.get("execute")
    if not isinstance(execute, dict):
        return
    spell = cast(Json, execute)
    printed = spell.get("printed_clause")
    if isinstance(printed, dict):
        fragment = printed.get("fragment")
        if (
            isinstance(fragment, str)
            and text.endswith(", " + fragment)
            and printed
            == {
                "face_name": face,
                "producer": {"Trigger": index},
                "depth": 0,
                "fragment": fragment,
            }
        ):
            del spell["printed_clause"]
    if (
        mode == "DamageReceived"
        and node.get("damage_received_grouping") == "PerRecipient"
        and node.get("valid_card") == {"type": "SelfRef"}
    ):
        del node["damage_received_grouping"]
    if (
        mode == "Drawn"
        and subject
        in (
            YOU,
            {
                "type": "Typed",
                "type_filters": [],
                "controller": "You",
                "properties": [],
            },
        )
        and text.startswith(("When you draw ", "Whenever you draw "))
    ):
        node["valid_target"] = None
    if mode == "LifeGained" and subject == YOU:
        node["valid_target"] = None
    if mode == "Phase" and (
        (subject == {"type": "Player"} and node.get("constraint") is None)
        or (
            subject == {"type": "Opponent"}
            and node.get("constraint") == {"type": "OnlyDuringOpponentsTurn"}
        )
    ):
        node["valid_target"] = None
    if mode in ("ChangesZone", "LeavesBattlefield"):
        # The zone change is about valid_card. A player target belongs to
        # the spell that executes, which still has to read that target.
        if subject == {"type": "Player"} and (
            "target player" in text.lower() or "target opponent" in text.lower()
        ):
            node["valid_target"] = None
        body = spell.get("effect")
        if (
            isinstance(body, dict)
            and body.get("type") == "Attach"
            and body.get("attachment") == {"type": "ParentTarget"}
            and node.get("valid_card") == {"type": "SelfRef"}
            and node.get("destination") == "Battlefield"
            and body.get("selection") == {"at_resolution": {}}
        ):
            del body["attachment"], body["selection"]


def convert(value: object, field: str) -> object:
    if isinstance(value, list):
        return [convert(item, field) for item in cast(list[object], value)]
    if not isinstance(value, dict):
        return value
    node = {key: convert(item, key) for key, item in cast(Json, value).items()}
    # A Vellum `Amount` is never negative (CR 107.1b), so a minimum of 0 adds nothing.
    if (
        node.get("type") == "ClampMin"
        and node.get("minimum") == 0
        and set(node) == {"type", "inner", "minimum"}
    ):
        return node["inner"]
    if field == "duration" and node == {
        "UntilNextStepOf": {"step": "Untap", "player": YOU}
    }:
        return "UntilControllerNextUntapStep"
    if field == "duration" and node == {"UntilEndOfNextTurnOf": {"player": YOU}}:
        return "UntilYourNextTurn"
    if field == "keywords":
        keyword(node)
    if field == "modal" and node.get("chooser") == YOU:
        del node["chooser"]
    if field == "multi_target" and wrapped(node.get("max"), "Fixed", "value"):
        node["max"] = cast(Json, node["max"])["value"]
    if field == "mode" and "ModifyCost" in node and "ReduceCost" not in node:
        cost = node["ModifyCost"]
        if isinstance(cost, dict) and cost.get("mode") == "Reduce":
            del cost["mode"]
            node["ReduceCost"] = node.pop("ModifyCost")
    if field == "additional_cost":
        data = node.get("data")
        if isinstance(data, dict):
            if node.get("type") == "Optional" and set(data) == {"cost"}:
                node["data"] = data["cost"]
            if node.get("type") == "Kicker" and set(data) == {"costs"}:
                costs = data["costs"]
                if isinstance(costs, list) and len(costs) == 1:
                    node["type"] = "Optional"
                    node["data"] = costs[0]
    if (
        node.get("event") == "Moved"
        and node.get("destination_zone") == "Battlefield"
        and node.get("valid_card") == {"type": "SelfRef"}
    ):
        del node["destination_zone"]
    if node.get("kind") in ("Activated", "Spell"):
        ability(node)
    if "type" in node:
        if (
            node["type"] == "Discard"
            and node.get("self_ref") is True
            and node.get("count") == ONE
        ):
            node["count"] = 1
        if node["type"] == "TapCreatures" and "count" not in node:
            requirement = node.get("requirement")
            if (
                isinstance(requirement, dict)
                and set(requirement) == {"requirement", "count"}
                and requirement["requirement"] == "count"
            ):
                node["count"] = requirement["count"]
                del node["requirement"]
                subject = node.get("filter")
                display = node.get("tap_display")
                if isinstance(subject, dict) and subject.get("controller") == "You":
                    types = subject.get("type_filters")
                    if display == {"type": "Creature"} and types == ["Creature"]:
                        del node["tap_display"]
                    elif wrapped(display, "ControlledSubtype", "subtype") and types == [
                        {"Subtype": cast(Json, display)["subtype"]}
                    ]:
                        del node["tap_display"]
        quantity(node)
        effect(node)
        return target(node)
    return node


def equip(node: Json, lines: list[str]) -> Json | None:
    """Phase now spells equip out as a tagged activation without a keyword.
    Only the ordinary equip target and the printed cost can take this form."""
    if node.get("ability_tag") != {"type": "Equip"}:
        return None
    cost = node.get("cost")
    line = node.get("description")
    if (
        not wrapped(cost, "Mana", "cost")
        or not isinstance(line, str)
        or line not in lines
        or not line.startswith("Equip ")
    ):
        return None
    mana = cast(Json, cost)["cost"]
    # Imported here: the bridge modules import this one.
    from .bridge.b14_words import equip_target

    target = equip_target(line)
    if target is None:
        return None
    expected: Json = {
        **SPELL,
        "kind": "Activated",
        "ability_tag": {"type": "Equip"},
        "activation_restrictions": [{"type": "AsSorcery"}],
        "cost": cost,
        "effect": {
            "type": "Attach",
            "target": target,
            "selection": {"at_resolution": {}},
        },
        "description": line,
    }
    return {"Equip": mana} if node == expected else None


def mode_words(modal: object, lines: list[str], context: render_diff.Context) -> None:
    """Writes each of a `modal` object's `mode_descriptions` as its "•" line does, where the
    line differs only in how it names the card."""
    if not isinstance(modal, dict):
        return
    descriptions = cast(Json, modal).get("mode_descriptions")
    if not isinstance(descriptions, list):
        return
    said = cast(list[str], descriptions)
    for i, description in enumerate(said):
        for line in lines:
            if (
                line.startswith("• ")
                and render_diff.unify_self_reference(line[2:], context) == description
            ):
                said[i] = line[2:]
                break


def card(entry: Json, lines: list[str], context: render_diff.Context) -> Json:
    result = entry.copy()
    for field in (
        "keywords",
        "abilities",
        "triggers",
        "replacements",
        "static_abilities",
        "modal",
        "additional_cost",
    ):
        if entry.get(field):
            result[field] = convert(entry[field], field)
    for index, event in enumerate(cast(list[Json], result.get("triggers", []))):
        trigger(event, index, result.get("name"))
    keywords = cast(list[object], result.get("keywords", []))
    for node in cast(list[Json], result.get("abilities", [])):
        replacement = equip(node, lines)
        if replacement is not None:
            keywords = [*keywords, replacement]
            result["keywords"] = keywords
    # Some readers check the printed subject ("this creature", for example).
    # Recover it only from a line with the very same self references.
    mode_words(result.get("modal"), lines, context)
    for node in cast(list[Json], result.get("abilities", [])):
        mode_words(node.get("modal"), lines, context)
    for node in cast(list[Json], result.get("triggers", [])):
        execute = node.get("execute")
        if not isinstance(execute, dict) or not cast(Json, execute).get("modal"):
            continue
        mode_words(cast(Json, execute)["modal"], lines, context)
        # The trigger's own words, before the choice its modes' header says.
        for line in lines:
            said = line.rpartition(", choose ")[0]
            if said and render_diff.unify_self_reference(said, context) == node.get(
                "description"
            ):
                node["description"] = said
    for field in ("abilities", "triggers", "replacements", "static_abilities"):
        for node in cast(list[Json], result.get(field, [])):
            description = node.get("description")
            if isinstance(description, str) and "~" in description:
                for line in lines:
                    said = render_diff.unify_self_reference(line, context)
                    name = str(result.get("name"))
                    if clause_text.same(said, description, name, False):
                        node["description"] = line
                        break
    expansions.consume(result)
    return result
