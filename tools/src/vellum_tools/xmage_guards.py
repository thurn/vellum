"""Scenarios the XMage exporter (`xmage.py`) refuses where XMage's own choices would make the
test fail for a reason that is not a rules difference."""

from __future__ import annotations

import json
import re
from collections.abc import Sequence
from pathlib import Path
from typing import TYPE_CHECKING, cast

from .card_facts import Cards, Json, Unsupported
from .mana_symbols import NUMBER_WORDS
from .payment_trace import turns_face_up
from . import paths, xmage_classes
from .xmage_java import ORDER, java_string

CARD_BUGS: Path = paths.REPO / "data" / "oracle-xmage-card-bugs.json"

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position


def next_non_discard_purpose(trace: Sequence[Position], index: int) -> str | None:
    """The purpose of the next decision after the current batch of discards."""
    for position in trace[index + 1 :]:
        if position.kind != "Priority" and position.purpose != "discard":
            return position.purpose
    return None


def taps_itself(cards: Cards, card: str, how: str, index: int) -> bool:
    """Whether paying the ability's cost taps its own source ({T}, CR 602.2b). An ability
    that doesn't, as Mutavault's "{1}: ..." doesn't, leaves its source free to be tapped
    for the mana that pays for it. An ability the exporter cannot read is assumed to."""
    ability = cards.ability(card, how, index)
    if ability is None:
        return True
    parts = cast(list[Json], cast(Json, ability.get("cost", {})).get("parts", []))
    return any(p["action"] == "Tap" and p.get("of") == "This" for p in parts)


def refuse_untapped_vault(exporter: Exporter, who: str, permanent: Json) -> None:
    """Refuses an untapped permanent of player A that enters tapped and doesn't untap (Time
    Vault), or that enters tapped with a stun counter (Tonberry), whose first untap only
    removes the counter (CR 122.1g). XMage's setup applies the replacement effect, so the
    permanent starts tapped, and the first untap step does not untap it. A scenario that
    asserts it untapped then fails ("tapped Tonberry of PlayerA expected:<0> but was:<1>"),
    an ability of the scenario that taps it is never activatable, and at the start of turn 1
    XMage asks its controller whether to skip the turn ("Missing CHOICE def") where Vellum's
    setup has asked nothing. Player B's
    permanents are untapped by `untapAtStart`."""
    if who != "playerA" or permanent["tapped"]:
        return
    oracle = exporter.cards.oracle.get(cast(str, permanent["card"]), "")
    listeners = [
        cast(str, other["card"])
        for player in cast("list[Json]", exporter.setup.get("players", []))
        for other in cast("list[Json]", player["battlefield"])
    ]
    if "enters tapped" in oracle and any(
        "becomes untapped" in exporter.cards.oracle.get(card, "") for card in listeners
    ):
        # The first untap step untaps it, which the listener sees and Vellum never had.
        raise Unsupported(
            f"an untapped {permanent['card']} in the starting position beside a "
            '"becomes untapped" ability, which XMage\'s first untap step triggers'
        )
    if "enters tapped" in oracle and (
        "doesn't untap during your untap step" in oracle or "stun counter" in oracle
    ):
        raise Unsupported(
            f"an untapped {permanent['card']} in the starting position, which XMage "
            "puts onto the battlefield tapped and never untaps"
        )


def refuse_setup_choice(exporter: Exporter, permanent: Json) -> None:
    """Refuses a permanent that must choose a player or a number as it enters.
    XMage applies the replacement effect before turn 1. Vellum's setup puts the
    permanent on the battlefield with no choice recorded."""
    card = cast(str, permanent["card"])
    oracle = exporter.cards.oracle.get(card, "")
    if "enters, choose a player" in oracle or (
        "enters, choose an opponent" in oracle and "to protect it" not in oracle
    ):
        raise Unsupported(
            f"{card} on the battlefield at setup, where XMage requires choosing a player"
        )

    if re.search(r"^As .+ enters, choose a number\b", oracle, re.M):
        raise Unsupported(
            f"{card} on the battlefield at setup, where XMage requires choosing a number"
        )


def refuse_unfiltered_copy_of_hand_cast(
    exporter: Exporter, who: str, permanent: Json
) -> None:
    """Refuses a permanent that copies spells cast "from anywhere other than your hand" on
    the battlefield of a player who casts one from their hand. XMage builds that trigger
    without the zone filter it declares, so it copies that spell too and gives a permanent
    copy haste."""
    oracle = exporter.cards.oracle.get(cast(str, permanent["card"]), "")
    if "from anywhere other than your hand, you may copy it" not in oracle:
        return
    for seat, setup in enumerate(cast("list[Json]", exporter.setup["players"])):
        if exporter.player(seat) != who:
            continue
        hand = set(cast("list[str]", setup["hand"]))
        hand -= set(cast("list[str]", setup["graveyard"]))
        hand -= set(cast("list[str]", setup["exile"]))
        if any(
            a["action"] == "Cast" and a["player"] == seat and a["card"] in hand
            for a in exporter.actions
        ):
            raise Unsupported(
                f"a spell cast from hand beside {permanent['card']}, which XMage copies"
            )


def refuse_declined_siege_cast(exporter: Exporter, source: str | None) -> None:
    """Refuses a player who declines to cast a defeated Siege. Under CR 310.12b the Siege
    is exiled and only the cast is optional, but XMage makes the whole trigger optional
    (`SiegeDefeatedTriggeredAbility`). Declining there skips the exile too, and the Siege
    goes to its owner's graveyard."""
    if source and "As a Siege enters" in exporter.cards.oracle.get(source, ""):
        raise Unsupported(
            f"declining to cast the defeated {source}, which XMage can only say by "
            "declining the exile too"
        )


def refuse_setup_discard_replacement(
    exporter: Exporter, permanent: Json, hand: Sequence[str]
) -> None:
    """Refuses a permanent on the battlefield at setup whose replacement effect offers a
    discard in place of entering (Mox Diamond) while its controller holds a card. XMage's
    setup applies the effect and asks that player, before turn 1 starts, whether to discard
    a land card ("Missing CHOICE def"), whereas Vellum's setup puts the permanent there
    without entering it and asks nothing. The exporter cannot see a hand card's types, so
    any non-empty hand refuses."""
    card = cast(str, permanent["card"])
    oracle = exporter.cards.oracle.get(card, "")
    if hand and re.search(r"would enter, you may discard an? \w+ card instead", oracle):
        raise Unsupported(
            f"{card} on the battlefield at setup, where XMage asks its controller "
            "whether to discard"
        )


def refuse_tapped_by_xmage(exporter: Exporter, who: str, card: str) -> None:
    """Refuses a {T} ability of `card` after XMage chose the sources of an earlier payment of
    `who`. A source that can make mana (a fetch land under Yavimaya, Cradle of Growth, which
    makes every land a Forest) may be one XMage tapped for it, so the ability is no longer
    activatable there ("Can't find ability to activate")."""
    if who in exporter.payments.left_to_xmage and (
        exporter.cards.change_land_types()
        or any(a["kind"] == "Mana" for a in exporter.cards.abilities(card))
    ):
        raise Unsupported(
            f"{card}'s {{T}} ability after XMage chose a payment's sources"
        )


def refuse_exhaust_mana(cards: Cards, taps: Sequence[str]) -> None:
    """Refuses a payment tapping for an exhaust mana ability, such as Loot, the
    Pathfinder's. XMage's exhaust ability uses the stack and makes no mana for a payment.
    """
    for card in taps:
        if any(
            a["kind"] == "Mana" and a.get("limit") == "Exhaust"
            for a in cards.abilities(card)
        ):
            raise Unsupported(f"{card}'s exhaust mana ability, which XMage lacks")


def refuse_tapped_land_under_type_change(exporter: Exporter, card: str) -> None:
    """Refuses playing a land that enters tapped while "Nonbasic lands are Islands" or the
    like is in the scenario. Setting its type removes that ability before it applies (CR
    305.7, CR 614.12), so Vellum and Forge put it in untapped, and XMage taps it."""
    cards = exporter.cards
    if "enters tapped" in cards.oracle.get(card, "") and any(
        "Nonbasic lands are " in cards.oracle.get(other, "") for other in cards.faces
    ):
        raise Unsupported(
            f"{card} played where nonbasic lands lose their abilities, which XMage "
            "still puts onto the battlefield tapped"
        )


def order_entering_untapped(exporter: Exporter, seat: object, card: str) -> None:
    """Answers XMage's question about a land that enters tapped, or taps unless its player pays
    life, where a permanent they start with says "Lands you control enter untapped." XMage asks
    which effect to apply first (CR 616.1), and then for the life. Vellum asks nothing: the
    land's own effect applies first, no life is paid, and the land enters untapped."""
    oracle = exporter.cards.oracle
    text = oracle.get(card, "")
    pays = "enters, you may pay" in text
    player = cast("list[Json]", exporter.setup["players"])[cast(int, seat)]
    if (pays or "enters tapped" in text) and any(
        "Lands you control enter untapped." in oracle.get(cast(str, p["card"]), "")
        for p in cast("list[Json]", player["battlefield"])
    ):
        who = exporter.player(seat)
        exporter.emit(f"setChoice({who}, {java_string(card)});")
        if pays:
            exporter.emit(f"setChoice({who}, false);")


def refuse_targeted_step_trigger(exporter: Exporter, step: str) -> None:
    """Refuses a stop at a step that a permanent in play has a targeted trigger for.
    XMage puts that trigger on the stack, and asks its controller for the target, as the
    step begins, before it stops there, where Vellum's last position is before the step.
    The script has no target for it ("Missing TARGET def")."""
    permanent = targeted_trigger_at(exporter, step, include_snapshot=True)
    if permanent is not None:
        raise Unsupported(
            f"a stop at {step}, which {permanent}'s targeted trigger begins"
        )


def refuse_cleanup_discard(exporter: Exporter, step: str) -> None:
    """Refuses a stop at cleanup with more cards in the active player's hand than their
    maximum. XMage has them discard as the step begins (see CR 514.1), before it stops there,
    where Vellum's last position is the end step. The script has no choice for it ("Missing
    CHOICE def"), and the snapshot does not name the hidden cards it could take."""
    snapshot = cast("int | None", exporter.entry.get("snapshot"))
    seats = cast(list[Json], exporter.setup["players"])
    if step != "Cleanup" or snapshot is None or len(seats) != 2:
        return
    active = (exporter.active + exporter.last[0] - 1) % len(seats)
    most = 7
    for permanent in cast(list[Json], seats[active].get("battlefield", [])):
        text = exporter.faces.oracle.get(cast(str, permanent["card"]), "").lower()
        if "no maximum hand size" in text:
            return
        if stated := re.search(r"your maximum hand size is (\w+)", text):
            most = NUMBER_WORDS.index(stated[1])
    for action in exporter.actions[snapshot:]:
        held = cast(Json, action.get("assertion", {}))
        if (
            (held.get("assert"), held.get("zone")) == ("Count", "Hand")
            and held.get("card") is None
            and held["player"] == active
            and cast(int, held["count"]) > most
        ):
            raise Unsupported("a stop at cleanup, as which the active player discards")


def refuse_unresolved_may_trigger(exporter: Exporter) -> None:
    """Refuses a stop with a cast-triggered `may` ability still on the stack. XMage
    resolves the stack after the last assertion to reach the stop step and asks its
    controller the `may` question ("Missing CHOICE def"), where Vellum stops with the
    trigger unresolved."""
    if not exporter.trace:
        return
    for item in exporter.trace[-1].stack:
        if item.get("spell"):
            continue
        name = cast(str, item["name"])
        for a in exporter.cards.abilities(name):
            if a.get("kind") != "Triggered" or a.get("trigger") != "Casts":
                continue
            instructions = cast(list[Json], a.get("instructions", []))
            if any(i.get("may") for i in instructions):
                raise Unsupported(
                    f"a stop with {name}'s optional cast trigger still on the stack"
                )


def refuse_unresolved_targeted_enters_trigger(exporter: Exporter) -> None:
    """Refuses a stop with a spell that has a targeted enters-the-battlefield trigger still
    on the stack. XMage resolves the stack after the last assertion to reach the stop step
    and asks its controller for the target ("Missing TARGET def"), where Vellum stops with
    the spell unresolved."""
    if not exporter.trace:
        return
    for item in exporter.trace[-1].stack:
        if not item.get("spell"):
            continue
        name = cast(str, item["name"])
        for a in exporter.cards.abilities(name):
            if (
                a.get("kind") == "Triggered"
                and a.get("trigger") == "Enters"
                and asks_as_it_triggers(a)
            ):
                raise Unsupported(
                    f"a stop with {name}'s targeted enters trigger still on the stack"
                )


def refuse_targeted_start_trigger(exporter: Exporter) -> None:
    """Refuses a setup that starts at a step a permanent of the setup has a targeted trigger
    for. XMage plays the start turn from its untap step with the setup's permanents already
    in play, so that trigger goes on the stack and asks for its target as the start step
    begins, where Vellum's setup starts with the step's triggers already done. The script
    has no target for it ("Missing TARGET def")."""
    step = cast(str, exporter.setup["step"])
    permanent = targeted_trigger_at(exporter, step)
    if permanent is not None:
        raise Unsupported(
            f"a start at {step}, which {permanent}'s targeted trigger begins"
        )


def asks_as_it_triggers(ability: Json) -> bool:
    """Whether a triggered ability's controller chooses a target or a mode as it goes on the
    stack (CR 603.3c and 603.3d). XMage asks for either there ("Missing MODE def")."""
    return bool(ability.get("targets") or ability.get("modal"))


def targeted_trigger_at(
    exporter: Exporter,
    step: str,
    *,
    include_snapshot: bool = False,
    include_copy_triggers: bool = False,
) -> str | None:
    """The name of a permanent with a targeted or modal trigger at the beginning of
    `step`: a step trigger of that step, or a main phase trigger when it is a main phase.
    When stopping a replay, also check for copy effects that could bring in a new trigger.
    """
    main = step in ("PrecombatMain", "PostcombatMain")
    permanents = [
        (cast(str, permanent["card"]), cast(int, permanent.get("face", 0)))
        for seat in cast(list[Json], exporter.setup["players"])
        for permanent in cast(list[Json], seat.get("battlefield", []))
    ]
    snapshot = cast("int | None", exporter.entry.get("snapshot"))
    if include_snapshot and snapshot is not None:
        for action in exporter.actions[snapshot:]:
            assertion = cast(Json, action.get("assertion", {}))
            if assertion.get("assert") == "PermanentState":
                permanent = cast(Json, assertion["object"])
                permanents.append((cast(str, permanent["name"]), 0))
    for name, face in permanents:
        for a in exporter.cards.abilities(name, face):
            if a["kind"] != "Triggered":
                continue
            if not asks_as_it_triggers(a) and not (
                include_copy_triggers
                and any(
                    i["kind"] == "CreateCopies"
                    for i in cast(list[Json], a.get("instructions", []))
                )
            ):
                continue
            if (a.get("trigger") == "Step" and a.get("trigger_step") == step) or (
                a.get("trigger") == "MainPhase" and main
            ):
                return name
    return None


def drop_inert_grants(cards: Cards, setup: Json, actions: Sequence[Json]) -> None:
    """Forgets the grants of a card that only sits in a graveyard or exile in the setup and
    that no action other than an assertion names. Its static ability grants nothing from
    there, so a land's mana is not made by the ability it would grant, and XMage's text for
    the land's own ability is the one to select."""
    dormant: set[str] = set()
    elsewhere: set[str] = set()
    for seat in cast(list[Json], setup.get("players", [])):
        for zone, entries in seat.items():
            if not isinstance(entries, list):
                continue
            names = {
                cast(str, e["card"] if isinstance(e, dict) else e)
                for e in entries
                if isinstance(e, str) or (isinstance(e, dict) and "card" in e)
            }
            (dormant if zone in ("graveyard", "exile") else elsewhere).update(names)
    # An assertion only looks at a card, as the scenario's count of its graveyard does.
    written = json.dumps([a for a in actions if a.get("action") != "Assert"])
    dormant -= elsewhere
    cards.grants = [
        (name, granted)
        for name, granted in cards.grants
        if name not in dormant or json.dumps(name) in written
    ]


def _announced_activation(exporter: Exporter, card: str) -> Json | None:
    """Find the ability the current series of answers is announcing."""
    for action in reversed(exporter.actions[: exporter.index]):
        if action["action"] == "Answer":
            continue
        if action["action"] == "Activate" and action["card"] == card:
            return exporter.cards.ability(
                *exporter.cards.ability_card(card, action["ability"])
            )
        break
    return None


def target_limit(exporter: Exporter, card: str, carried: int | None) -> int:
    """The target limit for the ability being announced in this replay."""
    return most_targets(
        exporter.cards,
        card,
        exporter.mode_picked,
        exporter.announced_x,
        carried,
        activated=_announced_activation(exporter, card),
    )


def most_targets(
    cards: Cards,
    card: str,
    mode: int | None,
    x: int | None,
    carried: int | None = None,
    *,
    activated: Json | None = None,
) -> int:
    """The maximum for the announced ability, or the first targeted ability if unspecified.
    `mode` selects a modal ability's printed mode and `x` is the announced value of X.
    `carried` gives the maximum directly for "up to that many"."""
    if carried is not None:
        return carried
    for ability in [activated] if activated is not None else cards.abilities(card):
        targets = cast(list[Json], ability.get("targets", []))
        if modes := cast(list[list[Json]], ability.get("mode_targets", [])):
            targets = modes[mode] if mode is not None else []
        if targets:
            # "Target player draws two cards. Tap up to two target creatures": the count
            # asked is the later spec's, which takes several.
            spec = next(
                (t for t in targets if t.get("count_x") or cast(int, t["count"]) > 1),
                targets[0],
            )
            counted = x is not None and spec.get("count_x")
            return cast(int, x if counted else spec["count"])
    return 0


def triggers_on_spell_or_permanent(cards: Cards, card: str) -> bool:
    """Whether a triggered ability of `card` targets a spell or a permanent."""
    return any(
        t["kind"] == "SpellOrPermanent"
        for a in cards.abilities(card)
        if a["kind"] == "Triggered"
        for t in cast(list[Json], a.get("targets", []))
    )


def forces_target_to_block(cards: Cards, source: str) -> bool:
    """Whether resolving `source` makes its target block if able, as provoke does, a block
    XMage declares itself before the scripted ones (`TestPlayer.selectBlockers`)."""
    return any(
        i["kind"] == "ChangeRule"
        and i.get("rule") == "BlocksIfAble"
        and str(i.get("objects", "")).startswith("Target")
        for i in cards.instructions(source)
    )


# "You may cast that card without paying its mana cost. Do this only once each turn."
CASTS_ONCE_EACH_TURN: re.Pattern[str] = re.compile(
    r"[Yy]ou may cast [^\n]*Do this only once each turn\."
)


def copies_itself_then_sacrifices(cards: Cards, source: str) -> bool:
    """Whether an ability of `source` creates a token that's a copy of it and then has a player
    choose a permanent to sacrifice, as Joo Dee, One of Many's does. The original and the token
    share a name, and XMage's test player takes whichever permanent of that name it finds first,
    in an order that changes from run to run. Vellum's pick by name is the older of the two, the
    original, which "[no copy]" after the name says to XMage."""
    for ability in cards.abilities(source):
        copied = False
        for instruction in cast(list[Json], ability.get("instructions", [])):
            if (
                instruction["kind"] == "CreateCopies"
                and instruction.get("objects") == "This"
            ):
                copied = True
            elif copied and instruction["kind"] == "SacrificeChosen":
                return True
    return False


def casts_once_each_turn(oracle: str) -> bool:
    """Whether a trigger with this text offers a cast and says "Do this only once each turn".
    XMage makes such a trigger optional (`TriggeredAbilityImpl.setDoOnlyOnceEachTurn`), so it
    asks whether to use the ability before the ability offers the cast. A declined cast is the
    no to that first question, and an accepted one needs a yes to each."""
    return CASTS_ONCE_EACH_TURN.search(oracle) is not None


def refuse_repeated_phase(trace: Sequence[Position]) -> None:
    """Refuses a trace that comes back to an earlier step of the same turn. XMage addresses
    commands by turn and step, so a repeated phase cannot be told from its earlier occurrence.
    """
    for before, after in zip(trace, trace[1:]):
        if before.turn == after.turn and ORDER.index(after.step) < ORDER.index(
            before.step
        ):
            raise Unsupported("a repeated phase in the same turn")


def is_random(exporter: Exporter) -> bool:
    """Whether the scenario is one of the random ones. A known difference in a scenario of a
    card is an entry of data/oracle-divergences.json or data/oracle-unconfirmed.json that names it. A seed draws other cards
    once cards are added, so no entry can name a random scenario, which is refused instead.
    """
    return exporter.export.card == "Generated"


def checked_payment(
    exporter: Exporter,
    who: str,
    p: Position,
    paid: Position,
    source: str | None,
) -> list[str]:
    """The commands of `Payments.pay` for the taps and mana of `paid`, unless a random scenario leaves the choice of sources
    to XMage where that choice matters (`refuse_guessed_sources`)."""
    payments = exporter.payments
    taps, mana = list(paid.taps), list(paid.mana)
    already_left = who in payments.left_to_xmage
    commands = payments.pay(who, exporter.at(p), bool(p.stack), taps, mana, source)
    refuse_guessed_sources(exporter, who, already_left, taps, commands)
    return commands


def refuse_guessed_sources(
    exporter: Exporter,
    who: str,
    already_left: bool,
    taps: Sequence[str],
    commands: Sequence[str],
) -> None:
    """Refuses, in a random scenario, a payment whose sources XMage chooses where its choice can change more than
    which lands are tapped: when it chose the sources of an earlier payment too
    (`already_left`) and may have used up one this payment needs, or when `who` has a source
    that costs something, such as Svyelunite Temple, which can be sacrificed for {U}{U}, or
    Ancient Tomb, which deals 2 damage."""
    if not is_random(exporter):
        return
    if who not in exporter.payments.left_to_xmage or not taps:
        return
    if already_left:
        if not commands:
            raise Unsupported("a payment after one XMage chose the sources of")
        return
    for name in sorted(exporter.payments.player_cards.get(who, set())):
        if any(map(costs_more_than_a_tap, exporter.cards.abilities(name))):
            raise Unsupported(
                f"a payment XMage chooses the sources of, beside {name}, whose mana "
                "costs more than a tap"
            )


def costs_more_than_a_tap(ability: Json) -> bool:
    """Whether a mana ability sacrifices something, or costs its player life or damage."""
    if ability["kind"] != "Mana":
        return False
    cost = cast(Json, ability.get("cost", {}))
    parts = cast(list[Json], cost.get("parts", []))
    instructions = cast(list[Json], ability.get("instructions", []))
    return any(part["action"] == "Sacrifice" for part in parts) or any(
        done["kind"] in ("DealDamage", "LoseLife") for done in instructions
    )


def refuse_copied_changeling(exporter: Exporter, assertion: Json) -> None:
    """Refuses, in a random scenario, a check of a permanent's creature types after a creature with changeling
    became a copy of another. XMage keeps every creature type on it (`CopyEffect` leaves
    `isAllCreatureTypes` set), but a copy has only the copied card's types (CR 707.2).
    """
    if not is_random(exporter) or cast(Json, assertion["state"])["all_creature_types"]:
        return
    earlier = exporter.actions[: exporter.index]
    candidates = {
        cast(str, permanent["card"])
        for player in cast(list[Json], exporter.setup["players"])
        for permanent in cast(list[Json], player["battlefield"])
    }
    candidates.update(cast(str, a["card"]) for a in earlier if a["action"] == "Cast")
    changelings = any(
        "Changeling" in exporter.cards.oracle.get(card, "") for card in candidates
    )
    copied = any(
        instruction["kind"] == "BecomeCopy"
        for action in earlier
        if action["action"] in ("Activate", "Cast")
        for ability in exporter.cards.abilities(cast(str, action["card"]))
        for instruction in cast(list[Json], ability.get("instructions", []))
    )
    if changelings and copied:
        raise Unsupported(
            "a creature with changeling that became a copy, which XMage leaves with "
            "every creature type"
        )


class MissedPasses:
    """How often each player passed while an object they did not answer resolved, on a stack
    that has since emptied. XMage runs a player's command the first time they hold priority,
    so without a pass for each of these, an ability activated in response to a land's trigger
    is activated in response to the fetch land before it."""

    def __init__(self) -> None:
        self.ongoing: dict[str, list[int]] = {}
        self.over: dict[str, list[int]] = {}

    def forget(self) -> None:
        self.ongoing.clear()
        self.over.clear()

    def resolved(self, waiting: set[str], index: int) -> None:
        for who in waiting:
            self.ongoing.setdefault(who, []).append(index)

    def before(self, who: str, waiting: set[str], stacked: bool) -> list[int]:
        """Which resolutions `who` must pass through before their next command.
        A command onto an empty stack passes by itself.
        """
        if not stacked:
            for other in waiting - {who}:
                if passed := self.ongoing.pop(other, None):
                    self.over.setdefault(other, []).extend(passed)
        self.ongoing.pop(who, None)
        missed = self.over.pop(who, [])
        return missed if stacked else []


def refuse_unanswered_scry(trace: Sequence[Position]) -> None:
    """XMage asks every scry and surveil, so a script that ends at one Vellum has not had
    answered runs into a question it has no answer for."""
    if trace and trace[-1].purpose in ("scry", "surveil"):
        raise Unsupported(
            f"an unanswered {trace[-1].purpose} at the end of the scenario"
        )


def has_tapped_for_mana_trigger(cards: Cards, taps: list[str]) -> bool:
    """Whether any card in the scenario has a non-mana trigger that tapping `taps` for mana
    could set off (e.g. Burning Earth, Manabarbs, or Gideon's Avenger's "Whenever a creature
    an opponent controls becomes tapped", which a creature tapped for mana sets off). A land that triggers only on its own tap,
    as Forbidden Orchard, matters only when it is one of `taps`. Pre-tapping lands at
    priority before `castSpell` would resolve those triggers before the spell is cast
    instead of stacking them above it.
    """
    for name in cards.faces:
        triggered = any(a.get("kind") == "Triggered" for a in cards.abilities(name))
        if triggered and any(
            p.startswith("Whenever a creature") and "becomes tapped" in p
            for p in cards.paragraphs(name)
        ):
            return True
        # Phyrexian Atlas's "Whenever this artifact becomes tapped" sees only its own tap.
        if (
            triggered
            and name in taps
            and any(
                re.search(r"\bWhenever this \w+ becomes tapped", p)
                for p in cards.paragraphs(name)
            )
        ):
            return True
        if triggered and any(
            "for mana," in p
            and "adds " not in p
            and "add " not in p.lower()
            and (name in taps or "you tap this land for mana," not in p)
            for p in cards.paragraphs(name)
        ):
            return True
    return False


def refuse_unsaid_plan(exporter: Exporter) -> None:
    """Refuses a payment plan that the taps the trace records don't say: which of two costs
    turns a card face up, or which mana in the pool pays."""
    if turns_face_up(exporter.actions, exporter.index):
        raise Unsupported("a choice between two costs of turning a card face up")
    after = exporter.trace[exporter.index + 1 : exporter.index + 2]
    if after and not after[0].taps and not after[0].mana:
        raise Unsupported("a payment plan of mana already in the pool")


def refuse_payment_taken_unasked(card: str, oracle: str) -> None:
    """Refuses a "counter unless its controller pays" that XMage's class for `card` collects
    without asking, as Spell Syphon's calls `cost.pay` with no `chooseUse`: its controller
    can't decline, where CR 118.12 lets them."""
    if (
        "unless its controller pays" in oracle
        and xmage_classes.uses(card, "cost.pay(")
        and not xmage_classes.uses(card, "chooseUse")
    ):
        raise Unsupported(f"{card}'s payment, which XMage takes without asking")


def pays_without_asking(card: str | None) -> bool:
    """Whether XMage's class for `card` opens a mana payment with no yes or no before it, as
    Overencumbered's does."""
    return (
        card is not None
        and xmage_classes.uses(card, "ManaCost(amount).pay(")
        and not xmage_classes.uses(card, "chooseUse")
    )


def targets_card(after: Sequence[Json]) -> bool:
    """Whether the answers right after a cast, which `after` starts with, target a card."""
    for action in after:
        if action["action"] != "Answer":
            return False
        if action["kind"] == "Target" and "card" in cast(Json, action["pick"]):
            return True
    return False


def refuse_card_bugs(
    setup: Json, actions: list[Json], random_trace: Sequence[Json] = ()
) -> None:
    """Refuses a scenario where XMage's version of a card differs from the card's text, as
    `data/oracle-xmage-card-bugs.json` lists. `counts_every_players` names a subtype whose
    permanents the card's bonus counts for every player, not only its controller.
    `sacrifices_nothing_as_it_leaves` is a leaves-the-battlefield sacrifice that XMage
    writes with its effect for "target player sacrifices" and no target.
    `needs_every_target` is a spell whose "up to one target" XMage requires, so it can't be
    cast without one. A spell with `loses_all_life_if_graveyard_nonempty` takes the player's
    entire life total when they leave cards in their graveyard. A scripted Done with cards
    still available shows when the bug applies. Named scenarios record their own divergences.
    `xmage_optional.leave_out_exile_offers` reads `exiles_without_asking`.
    """
    bugs = cast(dict[str, Json], json.loads(CARD_BUGS.read_text(encoding="utf-8")))
    asserted = [cast(Json, a["assertion"]) for a in actions if a["action"] == "Assert"]
    states = [
        (cast(Json, a["object"]), cast(Json, a["state"]))
        for a in asserted
        if a["assert"] == "PermanentState"
    ]
    for card, bug in bugs.items():
        if subtype := bug.get("counts_every_players"):
            owners = {of["player"] for of, _ in states if of["name"] == card}
            if owners and any(
                of["player"] not in owners
                and subtype in cast(list[str], state["subtypes"])
                for of, state in states
            ):
                raise Unsupported(f"XMage's {card} counts another player's {subtype}s")
        if bug.get("needs_every_target") and any(
            a["action"] == "Cast" and a.get("card") == card and not targets_card(rest)
            for a, *rest in (actions[i:] for i in range(len(actions)))
        ):
            raise Unsupported(f'XMage\'s {card} requires its "up to one target"')
        if (
            bug.get("needs_trigger_target")
            and any(
                entry == card or (isinstance(entry, dict) and entry.get("card") == card)
                for player in cast(list[Json], setup["players"])
                for zone in (
                    "battlefield",
                    "hand",
                    "library",
                    "graveyard",
                    "exile",
                    "command",
                )
                for entry in cast(list[object], player.get(zone, []))
            )
            and (
                any(
                    a["action"] == "Answer"
                    and a.get("kind") == "TargetCount"
                    and cast(Json, a["pick"]).get("n") == 0
                    for a in actions
                )
                or (
                    any(
                        a["action"] == "Answer" and a.get("kind") == "Attacker"
                        for a in actions
                    )
                    and not any(
                        a["action"] == "Answer"
                        and a.get("kind") == "TargetCount"
                        and cast(int, cast(Json, a["pick"]).get("n", 0)) > 0
                        for a in actions
                    )
                )
            )
        ):
            raise Unsupported(f'XMage\'s {card} requires its "up to one target"')
        if bug.get("loses_all_life_if_graveyard_nonempty"):
            for action, p in zip(actions, random_trace):
                if (
                    action.get("kind") == "ChooseUpTo"
                    and p.get("purpose") == "choose"
                    and cast(Json, action["pick"])["pick"] == "Done"
                    and (stack := cast(list[Json], p["stack"]))
                    and stack[-1]["name"] == card
                ):
                    raise Unsupported(
                        f"XMage's {card} takes all life from a player who leaves cards in their graveyard"
                    )
        # A card that started in one of these zones says nothing about its leaving.
        already = {
            zone
            for player in cast(list[Json], setup["players"])
            for zone in ("Graveyard", "Exile")
            if card in cast(list[str], player.get(zone.lower(), []))
        }
        if bug.get("sacrifices_nothing_as_it_leaves") and any(
            a["assert"] == "Count"
            and a.get("card") == card
            and a["zone"] in ("Graveyard", "Exile")
            and a["zone"] not in already
            and a["count"]
            for a in asserted
        ):
            raise Unsupported(f"XMage's {card} sacrifices nothing as it leaves")
        if (
            bug.get("missing_reflexive_trigger")
            and any(
                a["action"] == "Answer"
                and a.get("kind") == "Mode"
                and cast(int, cast(Json, a.get("pick", {})).get("n", 0)) > 0
                for a in actions
            )
            and any(a.get("card") == card for a in actions)
        ):
            raise Unsupported(f"XMage's {card} omits its reflexive trigger (CR 603.12)")


def keep_flip(answer: object) -> None:
    """Which of the coins flipped for one flip a player keeps (Vellum's purpose "keep-flip").

    XMage asks its computer player, not the script. That player answers yes, for heads, which is
    the coin that wins a flip it called heads.
    """
    if answer != "Yes":
        raise Unsupported("a coin that won the flip ignored for one that lost it")
