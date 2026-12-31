"""Export Vellum's scenarios for the Forge oracle (architecture §17.2).

`export` turns scenario dumps into Forge game states and scripted steps. It gives
a reason for unsupported scenarios.
"""

from __future__ import annotations

import json
import re
from collections.abc import Iterable, Mapping, Sequence
from pathlib import Path
from typing import cast

from .player_designations import DESIGNATIONS
from .additional_costs import add_cost_picks
from . import oracle_names
from .casting_facts import without_graveyard_way
from .given_costs import escape_threshold
from .payment_mana import made_by
from .forge_payment import (
    add_mode_mana,
    add_position_details,
    add_assist_payment,
    add_unless_payment,
    chooses_as_cost,
    floating_mana,
    mixed_mana,
    record_payment_pick,
    refuse_cost_choice,
    refuse_payment_choice,
    refuse_unexported_pick,
    replays_plan,
    resolve_after_choice,
    resolved_silently,
    retargets_as_it_resolves,
    sick_setup,
    starts_payment,
)
from .forge_sources import payment, taps
from .forge_rad import rad_setup
from .forge_positions import (
    advance_step,
    PHASES as PHASES,
    advance_to_snapshot,
    declined_empty_wish,
    last_setup_choice,
    leftover_mana,
    place,
    payment_doubt,
    resolve_cast_before,
    split_optional_choice,
)
from .moved_counters import add_moved, replays_move
from .oracle_choices import forge_color_sets, forge_purpose
from .oracle_counters import FORGE_ENUM_COUNTERS, require_counter
from .outlets import refuse_outlet_payments
from .random_choices import (
    activation_target,
    refuse_battlefield_throw,
    refuse_random_choices,
    refuse_random_discard_plays,
    refuse_random_keywords,
    refuse_random_piles,
)
from .keyword_bits import CHOSEN_KEYWORDS
from .xmage_choices import counter_kind_name
from .casting_facts import FACE_DOWN_KEYWORDS
from .card_facts import (
    as_their_own,
    Cards,
    ESCAPE,
    FACE_DOWN,
    FACE_DOWN_WARD,
    KEEP_BY_TYPE,
    Unsupported,
    SYMBOLS,
    named_cards,
)
from .forge_abilities import (
    ability_selector as ability_selector,
    activate_step,
    pay_life_step,
    plot_selector,
)
from .distribution import add_shares, chooses_some, replays_share
from .forge_casting import (
    cast_cost,
    casting_option,
    refuse_sacrifice_x_cast,
    resolves,
    splices_onto_cast,
)
from .forge_ante import ante_setup
from .forge_attractions import attraction_setup, opened_setup
from .forge_commander import commander_setup
from .forge_deck_colors import deck_colors_setup
from .forge_setup import (
    COUNTERS,
    card_faces as card_faces,
    permanent_text as permanent_text,
    state_text,
)
from .trigger_facts import forge_trigger_pick

JsonObject = dict[str, object]

# Vellum's Zone variants as Forge's ZoneType names.
ZONES: Mapping[str, str] = {
    zone: zone
    for zone in "Library Hand Battlefield Graveyard Exile Stack Command Ante".split()
}

# Vellum's ManaColor variants as the constants of Forge's forge.card.mana.ManaAtom.
COLORS: Mapping[str, str] = {
    "White": "WHITE",
    "Blue": "BLUE",
    "Black": "BLACK",
    "Red": "RED",
    "Green": "GREEN",
    "Colorless": "COLORLESS",
}

# Forge asks its own questions.
UNCHECKED_ASSERTS: frozenset[str] = frozenset({"Decision"})


def exiles_as_it_enters(cards: Cards, stack: list[JsonObject]) -> bool:
    """Whether the spell on top of the stack becomes a permanent that exiles cards its
    controller chooses as it enters, as Mimeoplasm does. No player pays a cost with them.
    """
    if not stack:
        return False
    return any(
        "enters, exile up to X" in p for p in cards.paragraphs(str(stack[-1]["name"]))
    )


def picks_a_pair(actions: list[JsonObject], trace: list[JsonObject], at: int) -> bool:
    """Whether the answer at `at` picks one of the two cards that a permanent exiles as it enters
    to become a copy of one of them, as The Mimeoplasm does: the player's next prompts are the rest
    of the pair and then which one to copy.
    """
    for i in range(at + 1, min(at + 3, len(actions))):
        purpose = actions[i].get("purpose", trace[i].get("purpose"))
        if purpose != "exile-cost":
            return purpose == "enter-as-copy"
    return False


def refuse_unequipped_tap(
    actions: list[JsonObject], setup: JsonObject, oracle: dict[str, str]
) -> None:
    """Forge offers "{3}: You may tap or untap equipped creature." (Sword of the Paruns, its third
    ability) only while the Equipment equips a creature, where the rules let it be activated at
    any time.
    """
    equipped: set[object] = {
        permanent["card"]
        for player in cast(list[JsonObject], setup["players"])
        for permanent in cast(list[JsonObject], player["battlefield"])
        if permanent.get("attached_to") is not None
    }
    for action in actions:
        if action["action"] != "Activate":
            continue
        card = cast(str, action["card"])
        if "You may tap or untap equipped creature." not in oracle.get(card, ""):
            continue
        if action["ability"] == {"Own": 3}:
            equipped.add(card)
        elif action["ability"] == {"Own": 2} and card not in equipped:
            raise Unsupported(f"{card}'s ability with nothing equipped")


def merge_type_orders(
    actions: list[JsonObject], trace: list[JsonObject], oracle: dict[str, str]
) -> set[int]:
    """"Choose an order for artifacts, creatures, and lands" (Rite of Ruin) is two answers of a
    card type in Vellum and one choice of a whole order in Forge. Names the first answer after the
    order, in place, and returns the indexes of the second answers, which Forge is not told.
    """
    seconds: set[int] = set()
    for i in range(min(len(actions), len(trace)) - 1):
        stack = cast(list[JsonObject], trace[i].get("stack", []))
        if (
            i in seconds
            or actions[i]["action"] != "Answer"
            or trace[i].get("purpose") != "card-type"
            or not stack
            or not oracle.get(cast(str, stack[-1]["name"]), "").startswith(
                "Choose an order for artifacts, creatures, and lands."
            )
        ):
            continue
        first, second = (
            cast(str, cast(JsonObject, a["pick"])["name"]) for a in actions[i : i + 2]
        )
        (third,) = {"Artifact", "Creature", "Land"} - {first, second}
        order = f"{first}, {second}, {third}"
        actions[i] = dict(actions[i], pick={"pick": "Named", "name": order})
        seconds.add(i + 1)
    return seconds


def step(action: JsonObject, cards: Cards, purpose: object = None) -> JsonObject | None:
    """Convert a Vellum action using card facts and the prompt purpose of an answer."""
    kind = action["action"]
    if kind == "PlayLand":
        return {"op": "play_land", "player": action["player"], "card": action["card"]}
    if kind == "Cast":
        card = cast(str, action["card"])
        face = cast(int, action["face"])
        spell = cards.cast_face(card, face)
        out: JsonObject = {"op": "cast", "player": action["player"], "card": card}
        costs = without_graveyard_way(cast(int, action["costs"]))
        cost = casting_option(cards, card, costs, face) if costs else None
        if face in (FACE_DOWN, FACE_DOWN_WARD):
            # Forge casts any face-down card through its cast-face-down ability.
            if cost not in (None, *FACE_DOWN_KEYWORDS):
                raise Unsupported(f"casting option {costs:#b} of face-down {card}")
            cost = "Morph"
        elif face or spell != card or cards.printed_name(card) != card:
            out["spell"] = spell
        if cost == "Fuse":
            out.pop("spell", None)  # The fused ability belongs to the whole card.
        if cost == "Aftermath":
            out["from_graveyard"] = True  # Forge casts the half by name.
            cost = None
        if cost == "FlashUntilCleanup":
            cost = (
                None  # The card's own permission costs nothing, so Forge names no cost.
            )
        if cost is not None:
            out.update(cast_cost(cards, card, costs, cost, face))
        if cards.forbids_spending_mana(card, face):
            out["forbids_spending_mana"] = True
        divided = cards.divided_total(card, face)
        if divided is not None:
            out["divided"] = divided
        if chooses_as_cost(cards, card, face):
            # The picks of `forge_payment.record_payment_pick` join it.
            out["choose-cost"] = []
        add_cost_picks(out, cards, card, face, costs)
        return out
    if kind == "Activate":
        return activate_step(cards, action)
    if kind == "TurnFaceUp":
        # Forge offers turning a manifested permanent face up as its "Unmanifest" ability.
        return {
            "op": "activate",
            "player": action["player"],
            "card": action["card"],
            "ability": "Unmanifest",
        }
    if kind == "Unlock":
        # Forge offers each locked door as an ability that says "Unlock [name]".
        return {
            "op": "activate",
            "player": action["player"],
            "card": action["card"],
            "ability": f"Unlock {action['door']}",
        }
    if kind == "EndEffect":
        # Forge gives the permanent an ability "[cost]: End Effect: ...", which it resolves at once.
        return {
            "op": "activate",
            "player": action["player"],
            "card": action["card"],
            "ability": "End Effect",
        }
    if kind == "CancelDelayed" and cards.grants_paid_action(cast(str, action["card"])):
        # Forge gives an effect in the command zone the ability "[cost]: You may pay ...".
        return {
            "op": "activate",
            "player": action["player"],
            "card": action["card"],
            "ability": "You may pay",
            "of_effect": True,
        }
    if kind == "PayLifeForMana":
        return pay_life_step(action)
    if kind == "PlotTop":
        # Forge offers the plot ability an effect gives the top card of a library, whose cost
        # is the card's mana cost, as it offers a printed one.
        card = cast(str, action["card"])
        return {
            "op": "activate",
            "player": action["player"],
            "card": card,
            "ability": plot_selector(cards.mana_costs.get(card, "")),
        }
    if kind == "Resolve":
        return {"op": "resolve"}
    if kind == "AdvanceTo":
        return advance_step(action)
    if kind == "Answer":
        pick = cast(JsonObject, action["pick"])
        if pick["pick"] == "Band":
            raise Unsupported("declaring an attacking band")
        if action["kind"] == "DamageDivision" and pick["pick"] == "Number":
            raise Unsupported("assigning an exact share of combat damage")
        # A plan, or the permanent chosen to pay a tap cost: Forge's AI pays its own costs.
        if pick["pick"] == "Plan":
            return None  # The sources the trace says were tapped chose the plan.
        if action["kind"] == "PaymentPlan":
            raise Unsupported("a chosen payment plan")
        if purpose == "phyrexian-cost" and pick == {"pick": "Number", "n": 0}:
            return (
                None  # All paid with mana, from the sources the trace says were tapped.
            )
        if action["kind"] == "Priority" and pick["pick"] == "Card":
            raise Unsupported("a mana ability activated at priority")
        refuse_cost_choice(purpose)
        if action["kind"] == "ChooseUpTo" and pick["pick"] == "Cast":
            raise Unsupported("casting while searching a library")
        if action["kind"] == "TriggerOrder" and pick["pick"] == "Trigger":
            pick = forge_trigger_pick(cards, pick)
        if action["kind"] == "CastOffer" and pick["pick"] == "Cast":
            card = cast(str, pick["card"])
            if pick["face"] != 0:
                raise Unsupported(
                    f"casting face {pick['face']} of {card} from an offer"
                )
            costs = cast(int, pick["costs"])
            pick = dict(pick)
            if costs:
                pick["cost"] = casting_option(cards, card, costs)
        answer_kind = action["kind"]
        if purpose in ("dungeon", "room") and pick["pick"] == "Named":
            answer_kind = "DungeonChoice"
        elif purpose == "surveil":
            answer_kind = (
                "SurveilGraveyard" if answer_kind == "ChooseUpTo" else "SurveilTop"
            )
        elif purpose in ("take-by-type", "take-by-cast-type"):
            # Forge asks once per type, so these picks need their own queue.
            answer_kind = "TakeByType"
        elif purpose in ("choose-pile", "choose-revealed-pile"):
            answer_kind = "ChoosePile"
        elif purpose == KEEP_BY_TYPE:
            answer_kind = "KeepByType"
        elif purpose == "divide-damage":
            answer_kind = "DivideDamage"
        elif purpose == "distribute-counters":
            answer_kind = "DistributeCounters"
        elif purpose == "add-counter-kind":
            pick = {"pick": "Named", "name": counter_kind_name(cast(int, pick["n"]))}
        elif purpose == "create-token-kind":
            # Forge names the choice after the token, without the word "Token".
            pick = dict(pick, name=cast(str, pick["name"]).removesuffix(" Token"))
        elif purpose == "card-to-copy":
            # Forge asks it as a choice of a card name among those listed.
            purpose = "card-name"
            pick = {"pick": "Card", "card": pick["name"]}
        elif purpose == "choose-keyword":
            n = cast(int, pick["n"])
            if n not in CHOSEN_KEYWORDS:
                raise Unsupported(f"choose-keyword value {n} is not a keyword bit")
            pick = {
                "pick": "Named",
                "name": CHOSEN_KEYWORDS[n].capitalize(),
            }
        return {
            "op": "answer",
            "player": action["player"],
            "kind": answer_kind,
            "purpose": purpose,
            "pick": pick,
        }
    if kind == "Assert":
        assertion = dict(cast(JsonObject, action["assertion"]))
        if assertion["assert"] in UNCHECKED_ASSERTS:
            return None
        if "zone" in assertion:
            zone = ZONES.get(cast(str, assertion["zone"]))
            if zone is None:
                raise Unsupported(f"an assert about the {assertion['zone']} zone")
            # Forge's command zone also holds the effect card it makes for each commander,
            # which an unnamed count would include.
            if zone == "Command" and assertion.get("card") is None:
                raise Unsupported("a count of every card in a command zone")
            assertion["zone"] = zone
        if assertion.get("designation") not in (None, *DESIGNATIONS):
            raise Unsupported(f"a {assertion['designation']} designation")
        if assertion["assert"] in ("CastAvailable", "ActivationAvailable"):
            assertion["card"] = cards.printed_name(cast(str, assertion["card"]))
        if assertion["assert"] == "StackObject" and not assertion["spell"]:
            # The triggered ability of a player's speed has no source (CR 702.179d), so each
            # engine names it after what it keeps the speed in.
            name = cast(str, assertion["name"])
            assertion["name"] = oracle_names.renamed("forge").get(name, name)
        if assertion["assert"] == "ManaValue":
            ref = cast(JsonObject, assertion["object"])
            if ref["zone"] != "Battlefield":
                raise Unsupported("a mana value assertion outside the battlefield")
        if assertion["assert"] == "Counters":
            assertion["kind"] = require_counter(
                COUNTERS, cast(str, assertion["kind"]), "Forge", "on a permanent"
            )
        if assertion["assert"] == "PlayerCounters":
            counter = COUNTERS.get(cast(str, assertion["kind"]))
            if counter is None or counter not in FORGE_ENUM_COUNTERS:
                raise Unsupported(
                    f"Forge cannot check {assertion['kind']} counters on a player"
                )
            assertion["kind"] = counter
        if assertion["assert"] == "Mana":
            assertion["color"] = COLORS[cast(str, assertion["color"])]
        return {"op": "assert", "assertion": assertion}
    raise Unsupported(f"action {kind}")


def forge_spelled(entry: JsonObject) -> JsonObject:
    """`entry` with every card named as Forge writes it. Its `card` and `name` label the
    result, so they stay."""
    text = json.dumps(entry, ensure_ascii=False)
    if (spelled := oracle_names.forge_spelling(text)) == text:
        return entry
    respelled = cast(JsonObject, json.loads(spelled))
    return {**respelled, "card": entry["card"], "name": entry["name"]}


def export(
    entries: Sequence[JsonObject],
    store: Path,
    *,
    names: Iterable[str] | None = None,
) -> tuple[list[JsonObject], list[JsonObject]]:
    """The dump's scenarios as harness input, and the unsupported ones with their reasons."""
    faces = card_faces(store, named_cards(entries) if names is None else names)
    oracle = {name: face.oracle for name, face in faces.items()}
    lands = {name for name, face in faces.items() if face.land}
    exported: list[JsonObject] = []
    skipped: list[JsonObject] = []
    for entry in entries:
        try:
            if "failure" in entry:
                raise Unsupported(f"Vellum fails it: {entry['failure']}")
            if cast(JsonObject, entry["setup"]).get("shared") is not None:
                raise Unsupported("no oracle plays a shared library")
            described = Cards(cast(JsonObject, entry.get("cards", {})), oracle)
            described.mana_costs = {
                name: face.mana_cost for name, face in faces.items()
            }
            if "Prepared" in described.shapes.values():
                raise Unsupported(
                    "the Forge exporter does not model prepared spell copies"
                )
            described.track_merges(cast(list[JsonObject], entry["actions"]))
            refuse_outlet_payments(
                described,
                cast(JsonObject, entry["setup"]),
                cast(list[JsonObject], entry["actions"]),
            )
            refuse_random_choices(described, cast(JsonObject, entry["setup"]))
            placed = cast(JsonObject, entry["setup"])
            for player in cast(list[JsonObject], placed["players"]):
                for permanent in cast(list[JsonObject], player.get("battlefield", [])):
                    described.refuse_unmade_player_choice(cast(str, permanent["card"]))
            refuse_random_piles(described, entry)
            refuse_random_keywords(described, entry)
            refuse_random_discard_plays(
                cast(list[JsonObject], entry["actions"]),
                cast(list[JsonObject], entry.get("trace", [])),
            )
            steps: list[JsonObject] = []
            unchecked = 0
            snapshot = cast("int | None", entry.get("snapshot"))
            paid_as_made = False
            # The players whose pool Forge's AI may have left otherwise than Vellum did.
            mixed_pools: set[object] = set()
            floating_pool = False
            trace = cast(list[JsonObject], entry.get("trace", []))
            refuse_battlefield_throw(described, trace)
            if any(position.get("subgame_depth") for position in trace):
                raise Unsupported("the exporter cannot script turns in a subgame")
            # The harness starts after the opening hand of a single game.
            if any(p.get("kind") == "KeepOrMulligan" for p in trace):
                raise Unsupported("opening-hand decisions after the scenario has begun")
            actions = [
                as_their_own(a, trace[i].get("decides_for")) if i < len(trace) else a
                for i, a in enumerate(cast(list[JsonObject], entry["actions"]))
            ]
            setup = cast(JsonObject, entry["setup"])
            snapshot_advance = advance_to_snapshot(actions, trace, snapshot)
            ordered = merge_type_orders(actions, trace, described.oracle)
            refuse_unequipped_tap(actions, setup, described.oracle)
            paying: JsonObject | None = None
            for i, action in enumerate(actions):
                position = trace[i] if i < len(trace) else {}
                forced_start = len(steps)
                # Include answers Vellum chose silently. Forge can offer more targets or
                # choose a different X, and needs the final Done for each damage division.
                for forced in cast(list[JsonObject], position.get("forced", [])):
                    purpose = forge_purpose(
                        described.oracle, forced.get("purpose"), position
                    )
                    answer = as_their_own(forced, forced.get("decides_for"))
                    if record_payment_pick(paying, answer, purpose):
                        continue
                    refuse_unexported_pick(paying, answer, purpose)
                    pick = cast(JsonObject, forced["pick"]).get("pick")
                    # Forge already attacks the opponent by default. An AttackTarget can
                    # also belong to a token entering attacking, outside declaration.
                    if (
                        forced["kind"] == "AttackTarget"
                        and pick == "DefendingPlayer"
                        and len(cast(list[JsonObject], setup["players"])) == 2
                    ):
                        # With more opponents, Forge needs each attacker's target.
                        continue
                    combat_pick = (
                        forced["kind"]
                        in ("Attacker", "Blocker", "AttackTarget", "BlockTarget")
                        and pick != "Done"
                        # A declaration Vellum made silently while advancing is the only
                        # legal one, an attack or a block a requirement forces, which the
                        # harness makes from Forge's own requirements during the advance.
                        and not (0 < i and actions[i - 1]["action"] == "AdvanceTo")
                    )
                    # Forge keeps a spell copy's target without asking when no other target
                    # exists, and the harness takes the only other target of one that must
                    # change itself, so neither forced answer has a matching Forge prompt.
                    if purpose in ("retarget", "change-target"):
                        continue
                    if (
                        forced["kind"] in ("Mode", "Target", "X", "DamageDivision")
                        or combat_pick
                        or purpose
                        in ("legend-rule", "delve", "convoke", "improvise", "surveil")
                    ):
                        forced_step = cast(JsonObject, step(answer, described, purpose))
                        add_position_details(
                            forced_step, {"stack": position.get("stack", []), **forced}
                        )
                        add_mode_mana(forced_step, answer, forced)
                        steps.append(forced_step)
                previous = actions[i - 1].get("kind") if 0 < i < len(trace) else None
                if previous in ("Mode", "Target") or (
                    previous == "ChooseObject"
                    and trace[i - 1].get("purpose") == "return-to-hand-cost"
                ):
                    replay = resolve_after_choice(trace[i - 1], position)
                    # A scripted Resolve already resolves what Vellum resolved silently.
                    if (
                        replay is not None
                        and action["action"] != "Resolve"
                        and not replays_move(steps, trace[i - 1].get("purpose"))
                        and not retargets_as_it_resolves(
                            steps, trace[i - 1].get("purpose")
                        )
                    ):
                        # The last mode can leave forced targets for this cast.
                        at = len(steps) if previous == "Mode" else forced_start
                        steps.insert(at, replay)
                if 0 < i < len(trace):
                    steps += resolved_silently(
                        steps, actions[i - 1], trace[i - 1], position, action
                    )
                if position.get("kind") == "Priority":
                    paying = None
                flashback = cast(list[str], position.get("flashback", []))
                if (
                    action["action"] == "Cast"
                    and action["costs"] != ESCAPE
                    and action["card"] in flashback
                ):
                    # The harness finds Forge's flashback spell but fails to play it.
                    raise Unsupported("casting a spell with flashback")
                purpose = forge_purpose(
                    described.oracle, position.get("purpose"), position
                )
                if declined_empty_wish(described, setup, action, position, purpose):
                    # Forge offers no card selection with an empty sideboard.
                    continue
                if position.get("mana_choices_remaining") is not None:
                    purpose = "resolving-mana-color"
                stack = cast(list[JsonObject], position.get("stack", []))
                if (
                    action.get("kind") == "ChooseUpTo"
                    and purpose == "exile-cost"
                    and stack
                    and described.unless(cast(str, stack[-1]["name"]), "Exile")
                ):
                    purpose = "unless-exile"
                if (
                    action.get("kind") == "YesNo"
                    and purpose == "look"
                    and stack
                    and described.puts_chosen_hand_card_onto_battlefield(
                        cast(str, stack[-1]["name"])
                    )
                ):
                    # Forge can ask whether to resolve the entire trigger before asking
                    # which hand card to move. Script this answer as part of the card pick.
                    action = {**action, "kind": "ChooseUpTo"}
                if (
                    action["action"] == "Answer"
                    and purpose == "pair"
                    and position.get("pairs_entering")
                    and stack
                    and cast(JsonObject, action["pick"]).get("card") is not None
                ):
                    # Vellum asks soulbond's second ability about the creature that entered;
                    # Forge offers the soulbond creature to pair it with.
                    pick = {
                        **cast(JsonObject, action["pick"]),
                        "card": stack[-1]["name"],
                    }
                    action = {**action, "pick": pick}
                if record_payment_pick(paying, action, purpose):
                    continue
                refuse_unexported_pick(paying, action, purpose)
                refuse_payment_choice(actions, trace, i)
                if (
                    action["action"] == "Answer"
                    and position.get("paying_objects")
                    and purpose in ("discard", "choose", "sacrifice")
                ):
                    # AiCostDecision pays these costs without asking the harness controller.
                    raise Unsupported(
                        "a choice of cards to discard or permanents to sacrifice for a cost"
                    )
                if (
                    action["action"] == "Answer"
                    and purpose == "pile-order"
                    and described.shapes.get(
                        cast(str, cast(JsonObject, action["pick"]).get("card"))
                    )
                    == "Meld"
                ):
                    # Forge puts the other card of a melded permanent above its own without
                    # asking (`GameAction.changeZone`); it asks the order of a merged
                    # permanent's cards, which the harness answers.
                    unchecked += 1
                    continue
                if replays_plan(action, paid_as_made):
                    # The payment's taps, replayed with the mana each made, chose the plan,
                    # but not which mana to leave over: where they made several colors, or an
                    # earlier payment left mana floating, that is still Forge's to choose.
                    if floating_pool:
                        mixed_pools.add(action["player"])
                    unchecked += 1
                    continue
                assertion = cast(JsonObject, action.get("assertion", {}))
                if (
                    assertion.get("assert") == "ManaPool"
                    and assertion["player"] in mixed_pools
                    and any(cast(list[int], assertion["amounts"]))
                ):
                    unchecked += 1
                    continue
                if (
                    snapshot is not None
                    and i >= snapshot
                    and trace[i].get("kind") != "Priority"
                ):
                    # A final assertion has no next scripted answer to bind it to a
                    # Forge prompt. Checking it at the next priority would see a
                    # different position, usually after the choice had resolved.
                    unchecked += 1
                    continue
                if (
                    splices_onto_cast(steps, action, purpose)
                    or replays_share(steps, purpose)
                    or (purpose == "may" and chooses_some(described, stack, action))
                    or replays_move(steps, purpose)
                ):
                    unchecked += 1
                    continue
                if (
                    action["action"] == "Resolve"
                    and purpose in ("exiled-piles", "trigger-order")
                    and resolves(steps)
                ):
                    # A Resolve at an open pile prompt or trigger order leaves that prompt
                    # open in Vellum. Forge needs only the Resolve that began resolution.
                    continue
                if i in ordered:
                    continue
                if purpose == "exile-cost" and (
                    exiles_as_it_enters(described, stack)
                    or picks_a_pair(actions, trace, i)
                ):
                    # Its controller picks these cards in Forge as the permanent enters.
                    purpose = "enters-exile"
                converted = step(action, described, purpose)
                if converted is not None:
                    place(converted, position)
                    if converted.get("purpose") == "one-of":
                        split_optional_choice(steps, converted, position)
                    if purpose == "madness" and not resolves(steps):
                        steps.append({"op": "resolve"})
                    add_position_details(converted, position)
                    add_mode_mana(converted, action, position)
                    add_shares(converted, described, trace, i)
                    add_moved(converted, described, actions, trace, i)
                    if purpose in (
                        "unless-pays",
                        "may-pay",
                        "reroll-dice",
                    ) and i + 1 < len(trace):
                        add_unless_payment(converted, trace[i + 1], described)
                    if purpose == "assist-pay":
                        add_assist_payment(converted, actions, trace, i, described)
                    kind = converted.get("kind")
                    if kind == "TakeByType" and "take_by_type_limit" in position:
                        converted["limit"] = position["take_by_type_limit"]
                    if kind == "KeepByType":
                        converted["category"] = position.get(
                            "keep_by_type_category", []
                        )
                if converted is not None and starts_payment(converted):
                    refuse_sacrifice_x_cast(converted, described)
                    if converted.get("cost") == "Escape":
                        graveyard = cast(
                            "list[int] | None", position.get("graveyard_cards")
                        )
                        needs = escape_threshold(described, cast(int, action["costs"]))
                        if graveyard and graveyard[cast(int, action["player"])] < needs:
                            # Forge offers this mode only if the other cards it exiles are
                            # already in the graveyard, before a discard or sacrifice adds one.
                            raise Unsupported(
                                "escape that needs a card another cost puts in the graveyard"
                            )
                    paying = (
                        converted if converted["op"] in ("cast", "activate") else None
                    )
                    tapped = taps(
                        action,
                        actions,
                        trace,
                        i,
                        described,
                        lands,
                        priced_activation=bool(converted.get("priced_mana")),
                    )
                    if converted["op"] in ("cast", "activate") and (
                        doubt := payment_doubt(action, actions, trace, i, tapped)
                    ):
                        converted["payment_doubt"] = doubt
                    if tapped:
                        destination = (
                            cast(JsonObject, converted["pick"])
                            if converted.get("kind") == "CastOffer"
                            else converted
                        )
                        destination["taps"] = tapped
                    paid_as_made = any(isinstance(t, dict) for t in tapped) and len(
                        tapped
                    ) == len(payment(action, actions, trace, i))
                    if (
                        paying is not None
                        and paid_as_made
                        and not paying.get("mana")
                        and (kept := leftover_mana(actions, trace, i))
                    ):
                        paying["keep_mana"] = kept
                    # Forge may otherwise spend its choice of colors on the generic cost.
                    if "keep_mana" not in converted and mixed_mana(actions, trace, i):
                        mixed_pools.add(action.get("player"))
                    else:
                        mixed_pools.discard(action.get("player"))
                    floating_pool = "keep_mana" not in converted and floating_mana(
                        actions, trace, i
                    )
                if snapshot_advance is not None and i == snapshot_advance[0]:
                    steps.append(snapshot_advance[1])
                if converted is None:
                    unchecked += 1
                else:
                    resolve_cast_before(steps, converted, actions, trace, i)
                    if (
                        purpose == "resolving-mana-color"
                        and converted.get("kind") == "ChooseUpTo"
                    ):
                        # Forge asks whether to add mana before it asks for the color.
                        declined = cast(JsonObject, converted["pick"])["pick"] == "Done"
                        steps.append(
                            converted
                            | {
                                "kind": "YesNo",
                                "purpose": "may",
                                "pick": {"pick": "No" if declined else "Yes"},
                            }
                        )
                        if declined:
                            continue
                    steps.append(converted)
                    if converted.get("of_effect"):
                        # Vellum carries it out at once, where Forge puts it on the stack.
                        steps.append({"op": "resolve"})
                    if (target := activation_target(actions, trace, i)) is not None:
                        steps.append(
                            {
                                "op": "answer",
                                "player": converted["player"],
                                "kind": "RandomTarget",
                                "pick": target,
                            }
                        )
            steps = forge_color_sets(steps)
            scenario: JsonObject = {
                "card": entry["card"],
                "name": entry["name"],
                "seed": setup["seed"],
                "state": state_text(setup, faces, store, described),
                "steps": steps,
                "unchecked": unchecked,
                **{key: setup[key] for key in ("day_night",) if key in setup},
            }
            if sick := sick_setup(setup):
                scenario["sick"] = sick
            if trace and (last := last_setup_choice(steps, trace[0])) is not None:
                scenario["setup_target"] = last
            scenario["players"] = len(cast(list[JsonObject], setup["players"]))
            if (commander := commander_setup(setup)) is not None:
                scenario["commander"] = commander
            if (ante := ante_setup(setup, described.printed_name)) is not None:
                scenario["ante"] = ante
            if (attractions := attraction_setup(setup)) is not None:
                scenario["attractions"] = attractions
            if (opened := opened_setup(setup)) is not None:
                scenario["opened"] = opened
            players = cast(list[JsonObject], setup["players"])
            if any(notes := [p.get("draft_notes") for p in players]):
                # What each seat noted in its draft, which GameState cannot say.
                scenario["draft_notes"] = notes
            if marked := deck_colors_setup(setup, described.printed_name):
                scenario["deck_colors"] = marked
            if (ring := ring_setup(setup)) is not None:
                # GameState has no line for the Ring: the harness sets it after loading.
                scenario["ring"] = ring
            if (rad := rad_setup(setup)) is not None:
                scenario["rad"] = rad
            if "final" in entry:
                scenario["final"] = entry["final"]
            if steps and steps[0]["op"] == "resolve":
                # Vellum opened with something on the stack, which a GameState can cause
                # only by a trigger of loading it, as when an unattached Aura goes to the
                # graveyard. The harness reports the scenario unsupported if Forge puts no
                # such trigger on its stack.
                scenario["opening_stack"] = 1
            elif trace and trace[0].get("kind") == "Priority" and steps:
                opening_stack = cast("list[JsonObject] | None", trace[0].get("stack"))
                if opening_stack and steps[0].get("kind") == "Priority":
                    scenario["opening_stack"] = len(opening_stack)
            # The dump's trace records Vellum's coin flips and die rolls; the harness replays
            # them. Without a trace, a scenario that flips a coin or rolls a die is unsupported.
            if "trace" in entry:
                positions = cast(list[JsonObject], entry["trace"])
                scenario["flips"] = [
                    flip
                    for position in positions
                    for flip in cast(list[JsonObject], position["flips"])
                ]
                scenario["rolls"] = [
                    roll
                    for i, position in enumerate(positions)
                    if activation_target(actions, trace, i - 1) is None
                    for roll in cast(list[JsonObject], position.get("rolls", []))
                ]
            exported.append(forge_spelled(scenario))
        except Unsupported as e:
            skipped.append(
                {"card": entry["card"], "name": entry["name"], "reason": str(e)}
            )
    return exported, skipped


def ring_setup(setup: JsonObject) -> list[JsonObject] | None:
    """Each seat's Ring level and Ring-bearer's name, or None when no player has the Ring."""
    players = cast(list[JsonObject], setup["players"])
    if not any(p.get("ring_level") or p.get("ring_bearer") for p in players):
        return None
    return [
        {"level": p.get("ring_level", 0), "bearer": p.get("ring_bearer")}
        for p in players
    ]
