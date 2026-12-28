"""Export Vellum's scenarios for the Forge oracle (architecture §17.2).

`export` turns scenario dumps into Forge game states and scripted steps. It gives
a reason for unsupported scenarios.
"""

from __future__ import annotations

import json
import re
from collections.abc import Iterable, Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import cast

from .additional_costs import taps_as_cost
from . import card_store, oracle_names
from .casting_facts import without_graveyard_way
from .payment_mana import made_by
from .forge_payment import (
    add_mode_mana,
    add_position_details,
    add_unless_payment,
    chooses_as_cost,
    floating_mana,
    mixed_mana,
    payment,
    record_payment_pick,
    refuse_cost_choice,
    refuse_payment_choice,
    refuse_unexported_pick,
    replays_plan,
    resolve_after_choice,
    resolved_in_cast,
    resolved_silently,
    sick_setup,
    starts_payment,
    taps,
)
from .forge_positions import (
    advance_step,
    PHASES as PHASES,
    advance_to_snapshot,
    last_setup_choice,
    place,
    payment_doubt,
)
from .moved_counters import add_moved, replays_move
from .oracle_choices import forge_purpose
from .oracle_counters import FORGE_ENUM_COUNTERS, forge_counters, require_counter
from .outlets import refuse_outlet_payments
from .random_choices import refuse_random_choices, refuse_random_piles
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
    DESIGNATIONS,
    named_cards,
    UNLOCKED_DOORS,
)
from .forge_abilities import (
    ability_selector as ability_selector,
    activate_step,
    plot_selector,
)
from .distribution import add_shares, replays_share
from .oracle_tokens import token_script
from .forge_casting import (
    cast_cost,
    casting_option,
    melded,
    placed_face,
    refuse_sacrifice_x_cast,
    resolves,
    splices_onto_cast,
)
from .forge_ante import ante_setup, listed
from .forge_commander import CommanderMark, commander_setup
from .trigger_facts import forge_trigger_pick

JsonObject = dict[str, object]

# Vellum's CounterKind variants as Forge's counter names.
COUNTERS: Mapping[str, str] = forge_counters()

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

# Asserts about Vellum's decision surface (who decides what among how many candidates) have no
# Forge counterpart: Forge's questions are its own. They are left unchecked and counted.
UNCHECKED_ASSERTS: frozenset[str] = frozenset({"Decision"})


@dataclass(frozen=True)
class Card:
    loyalty: int | None
    oracle: str
    land: bool
    defense: int | None = None
    mana_cost: str = ""


def card_faces(store: Path, names: Iterable[str]) -> dict[str, Card]:
    """Every face name of the cards in `names` and of their tokens in the card store with what a
    GameState line needs, its printed loyalty, which GameState does not supply on its own, and
    its Oracle text and mana cost, from which Forge builds its description of an ability.
    """
    faces: dict[str, Card] = {}
    found, tokens = card_store.named(store, names)
    for record in [*found, *tokens]:
        for face in cast(list[JsonObject], record["faces"]):
            loyalty = face.get("loyalty")
            defense = face.get("defense")
            # A loyalty of X is that of the spell, so a permanent placed without
            # counters has none.
            faces[cast(str, face["name"])] = Card(
                int(cast(str, loyalty)) if loyalty not in (None, "X") else None,
                cast(str, face.get("oracle_text", "")),
                "Land" in str(face.get("type_line", "")).split("—", 1)[0].split(),
                int(cast(str, defense)) if defense is not None else None,
                cast(str, face.get("mana_cost", "")),
            )
    return faces


def face_name(card: str, face: int, faces: Mapping[str, Card], store: Path) -> str:
    """The name of face `face` of the card named `card`."""
    if face == 0:
        return card
    with card_store.Store(store) as cards_store:
        record = cards_store.card(card)
    if record is not None:
        names = [cast(str, f["name"]) for f in cast(list[JsonObject], record["faces"])]
        if names[0] == card and face < len(names):
            return names[face]
    raise Unsupported(f"no face {face} of {card}")


def state_text(
    setup: JsonObject, faces: Mapping[str, Card], store: Path, cards: Cards
) -> str:
    """The scenario's setup as a GameState text: one `key=value` line each."""
    cards.refuse_unplaceable_setup(setup)
    players = cast(list[JsonObject], setup["players"])
    lines = [
        f"turn={setup['turn']}",
        f"activeplayer=p{setup['active']}",
        f"activephase={PHASES[cast(str, setup['step'])]}",
        # Every permanent has been under its controller's control since their turn began.
        "removesummoningsickness=true",
    ]
    for seat, player in enumerate(players):
        lines.append(f"p{seat}life={player['life']}")
        if player.get("speed"):
            # GameState gives a player with speed the speed's inherent ability as it loads.
            lines.append(f"p{seat}speed={player['speed']}")
        counters = []
        for entry in cast(list[JsonObject], player.get("counters", [])):
            kind = COUNTERS.get(cast(str, entry["kind"]))
            if kind is None:
                raise Unsupported(f"starting {entry['kind']} counters on a player")
            counters.append(f"{kind}={entry['count']}")
        if counters:
            lines.append(f"p{seat}counters={','.join(counters)}")
        marker = CommanderMark(cast(list[str], player.get("commanders", [])))
        command = cast(list[str], player.get("command", []))
        if command:
            # A commander that starts in the command zone is one Forge's GameState marks.
            printed = ";".join(marker.mark(cards.printed_name(n), n) for n in command)
            lines.append(f"p{seat}command={printed}")
        for zone in ("hand", "graveyard", "exile", "library"):
            # GameState lists every zone top first, as the dump does.
            names = listed(player, zone)
            printed = ";".join(marker.mark(cards.printed_name(n), n) for n in names)
            lines.append(f"p{seat}{zone}={printed}")
        sideboard = cast(list[str], player.get("sideboard", []))
        if sideboard:
            printed = ";".join(cards.printed_name(name) for name in sideboard)
            lines.append(f"p{seat}sideboard={printed}")
        permanents = []
        for permanent in cast(list[JsonObject], player["battlefield"]):
            text = (
                room_text(permanent)
                if cards.shapes.get(cast(str, permanent["card"])) == "Room"
                else permanent_text(permanent, faces, store, cards.faces)
            )
            text += melded(cards, cast(str, permanent["card"]))
            permanents.append(marker.mark(text, cast(str, permanent["card"])))
        lines.append(f"p{seat}battlefield={';'.join(permanents)}")
    return "\n".join(lines)


def room_text(permanent: JsonObject) -> str:
    """A Room's GameState entry, which names each door that it has unlocked."""
    parts = [cast(str, permanent["card"]), "NoETBTrigs"]
    if permanent["tapped"]:
        parts.append("Tapped")
    if permanent["counters"] is not None:
        raise Unsupported(f"{permanent['card']} starting with counters")
    for unlocked, state in zip(
        UNLOCKED_DOORS[placed_face(permanent)], ("LeftSplit", "RightSplit")
    ):
        if unlocked:
            parts.append(f"UnlockedRoom:{state}")
    return "|".join(parts)


def permanent_text(
    permanent: JsonObject,
    faces: Mapping[str, Card],
    store: Path,
    named: Iterable[str] = (),
) -> str:
    card = cast(str, permanent["card"])
    if permanent.get("token") and (script := token_script(store, card, named)):
        index, placed = 0, f"T:{script}"
    else:
        index, placed = placed_face(permanent), card
    # These permanents start on the battlefield. Forge's NoETBTrigs setup path
    # places them there without an origin zone, bypassing entry replacements.
    parts = [placed, "NoETBTrigs"]
    if permanent["tapped"]:
        parts.append("Tapped")
    if index:
        parts.append("Transformed")
    counters = cast(JsonObject | None, permanent["counters"])
    up = faces.get(face_name(card, index, faces, store))
    if counters is not None:
        kind = require_counter(
            COUNTERS, cast(str, counters["kind"]), "Forge", "on a permanent"
        )
        parts.append(f"Counters:{kind}={counters['count']}")
    elif up is not None and up.loyalty is not None:
        # GameState sets a permanent's counters to the listed ones, none if there are none:
        # a planeswalker needs its printed loyalty spelled out.
        parts.append(f"Counters:LOYALTY={up.loyalty}")
    elif up is not None and up.defense is not None:
        # Likewise a battle needs its printed defense (CR 310.4b).
        parts.append(f"Counters:DEFENSE={up.defense}")
    return "|".join(parts)


def exiles_as_it_enters(cards: Cards, stack: list[JsonObject]) -> bool:
    """Whether the spell on top of the stack becomes a permanent that exiles cards its
    controller chooses as it enters, as Mimeoplasm does. No player pays a cost with them.
    """
    if not stack:
        return False
    return any(
        "enters, exile up to X" in p for p in cards.paragraphs(str(stack[-1]["name"]))
    )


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
        if taps_as_cost(cards, card, face):
            out["tap-chosen"] = []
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
            pick = {
                "pick": "Named",
                "name": CHOSEN_KEYWORDS[cast(int, pick["n"])].capitalize(),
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
    """`entry` with every card named as Forge writes it, which has a colon for the saltillo
    (꞉) of `Ratonhnhaké꞉ton`. Its `card` and `name` label the result, so they stay."""
    text = json.dumps(entry, ensure_ascii=False)
    if "\ua789" not in text:
        return entry
    spelled = cast(JsonObject, json.loads(text.replace("\ua789", ":")))
    return {**spelled, "card": entry["card"], "name": entry["name"]}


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
            refuse_random_piles(described, entry)
            steps: list[JsonObject] = []
            unchecked = 0
            snapshot = cast("int | None", entry.get("snapshot"))
            paid_as_made = False
            # The players whose pool Forge's AI may have left otherwise than Vellum did.
            mixed_pools: set[object] = set()
            floating_pool = False
            trace = cast(list[JsonObject], entry.get("trace", []))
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
                if position.get("mana_choices_remaining") is not None:
                    purpose = "resolving-mana-color"
                stack = cast(list[JsonObject], position.get("stack", []))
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
                if (
                    action["action"] == "Assert"
                    and cast(JsonObject, action["assertion"])["assert"] == "ManaPool"
                    and cast(JsonObject, action["assertion"])["player"] in mixed_pools
                    and any(
                        cast(
                            list[int], cast(JsonObject, action["assertion"])["amounts"]
                        )
                    )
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
                    or replays_move(steps, purpose)
                ):
                    unchecked += 1
                    continue
                if purpose == "exile-cost" and exiles_as_it_enters(described, stack):
                    # Its controller picks these cards in Forge as the permanent enters.
                    purpose = "enters-exile"
                converted = step(action, described, purpose)
                if converted is not None:
                    if purpose == "madness" and not resolves(steps):
                        steps.append({"op": "resolve"})
                    add_position_details(converted, position)
                    add_mode_mana(converted, action, position)
                    add_shares(converted, described, trace, i)
                    add_moved(converted, described, actions, trace, i)
                    if purpose in ("unless-pays", "may-pay") and i + 1 < len(trace):
                        add_unless_payment(converted, trace[i + 1], described)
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
                        if graveyard and graveyard[cast(int, action["player"])] < 4:
                            # Forge offers this mode only if there are already three other
                            # cards in the graveyard, before a discard or sacrifice can add one.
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
                    # Mana of several colors leaves the rest of the payment to Forge's AI.
                    if mixed_mana(actions, trace, i):
                        mixed_pools.add(action.get("player"))
                    else:
                        mixed_pools.discard(action.get("player"))
                    floating_pool = floating_mana(actions, trace, i)
                if snapshot_advance is not None and i == snapshot_advance[0]:
                    steps.append(snapshot_advance[1])
                if converted is None:
                    unchecked += 1
                else:
                    if (
                        converted["op"] == "resolve"
                        and i > 0
                        and resolved_in_cast(actions, trace, i)
                        and i + 1 < len(trace)
                        and trace[i + 1].get("kind") == "Priority"
                    ):
                        # The spell cast just before, perhaps with targets answered as it
                        # was cast, resolved as it was cast in Vellum, and Forge's stack
                        # still holds it: the harness resolves it first,
                        # down to the stack Vellum had as the Resolve began. Only where the
                        # Resolve ends at a priority: one that stops at a choice while an
                        # ability resolves leaves the rest of the stack to later steps.
                        converted["stack"] = len(
                            cast(list[JsonObject], trace[i].get("stack", []))
                        )
                    place(converted, position)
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
            if (ring := ring_setup(setup)) is not None:
                # GameState has no line for the Ring: the harness sets it after loading.
                scenario["ring"] = ring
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
                    for position in positions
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
