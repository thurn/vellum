"""XMage's vocabulary for the XMage exporter (`xmage.py`): its steps, counters, mana types and choices,
the faces of cards in the store it needs, the assertions it states Vellum's in, and the Java
test classes the exports are written as."""

from __future__ import annotations

import json
import re
from collections.abc import Callable, Iterable, Sequence
from dataclasses import dataclass, field
from pathlib import Path
from typing import cast

from .player_designations import DESIGNATIONS
from . import oracle_names, xmage_classes, xmage_commander
from .oracle_names import xmage_spelling as xmage_spelling
from .oracle_tokens import xmage_token
from .oracle_counters import PT_COUNTERS, require_counter, xmage_counters
from .card_store import named
from .given_costs import UNNAMED, given_keyed
from .casting_facts import (
    FACE_DOWN_KEYWORDS,
    FACE_DOWN_WARD,
    GRANTED_HARMONIZE,
    GRANTED_MAYHEM,
    GRANTED_RETRACE,
    without_graveyard_way,
    face_down_keyword,
)
from .card_facts import (
    FACE_DOWN,
    FREE,
    Cards,
    Json,
    Unsupported,
    setup_face,
    token_combat_facts,
)
from .xmage_classes import xmage_cards as xmage_cards
from .xmage_rooms import room_card

PACKAGE = "org.mage.test.vellum"
BASE: Path = Path(__file__).parent / "VellumScenarioTest.java"

# The answers XMage takes from the choice queue, by Vellum decision kind: with these, a
# waterbend's permanents, which Vellum asks as a payment whose purpose says so.
CHOICE_KINDS = ("ChooseUpTo", "ChooseObject", "TriggerOrder")
YES_NO_KINDS = ("YesNo", "CastOffer")
# The purposes of the questions that ask how many times to pay a repeated cost.
REPEATED: frozenset[str] = frozenset({"replicate", "multikicker", "squad"})
# The colors by the number Vellum gives each, in the order of CR 105.1 ("white, blue, black,
# red, and green"), as XMage's color choice names them.
COLORS = ("White", "Blue", "Black", "Red", "Green")
# The name XMage chooses for Vellum's "another card", which stands for every name no card of the
# game has: a real card that no scenario uses.
ANOTHER_CARD = "Black Lotus"


def creature_type(name: object) -> str:
    """The creature type XMage names (`ChoiceCreatureType`) for Vellum's `name` of one: the same,
    but for Vellum's "Another creature type", a type no card of the game has, which is a Kithkin:
    no card a scenario uses is one."""
    text = cast(str, name)
    return "Kithkin" if text == "Another creature type" else text


def planeswalker_type(name: object) -> str:
    """The planeswalker type XMage names (`ChoicePlaneswalkerType`) for Vellum's `name` of one: the
    same, but for Vellum's "Another planeswalker type", which is an Estrid: no card a scenario uses
    is one."""
    text = cast(str, name)
    return "Estrid" if text == "Another planeswalker type" else text


# Vellum's TurnStep names to XMage's PhaseStep, in turn order.
STEPS: dict[str, str] = {
    "Untap": "UNTAP",
    "Upkeep": "UPKEEP",
    "Draw": "DRAW",
    "PrecombatMain": "PRECOMBAT_MAIN",
    "BeginningOfCombat": "BEGIN_COMBAT",
    "DeclareAttackers": "DECLARE_ATTACKERS",
    "DeclareBlockers": "DECLARE_BLOCKERS",
    "FirstStrikeDamage": "FIRST_COMBAT_DAMAGE",
    "CombatDamage": "COMBAT_DAMAGE",
    "EndOfCombat": "END_COMBAT",
    "PostcombatMain": "POSTCOMBAT_MAIN",
    "End": "END_TURN",
    "Cleanup": "CLEANUP",
}
ORDER: list[str] = list(STEPS)
# The steps every turn has, where a game can stop: combat's middle steps are skipped without
# attackers, and the first-strike step without first strike.
EVERY_TURN = (
    "Untap",
    "Upkeep",
    "Draw",
    "PrecombatMain",
    "BeginningOfCombat",
    "EndOfCombat",
    "PostcombatMain",
    "End",
    "Cleanup",
)

COUNTERS: dict[str, str] = xmage_counters()
MANA: dict[str, str] = {
    "White": "WHITE",
    "Blue": "BLUE",
    "Black": "BLACK",
    "Red": "RED",
    "Green": "GREEN",
    "Colorless": "COLORLESS",
}

# Number words as Oracle text writes a count of counters.
NUMBER_WORDS: dict[str, int] = {
    "a": 1,
    "an": 1,
    "one": 1,
    "two": 2,
    "three": 3,
    "four": 4,
    "five": 5,
    "six": 6,
    "seven": 7,
    "eight": 8,
    "nine": 9,
    "ten": 10,
}


def entering_counters(oracle: str, kind: str) -> int:
    """How many counters of Vellum's kind `kind` a permanent with this Oracle text enters with
    ("Dark Depths enters with ten ice counters on it"), which XMage's `addCard` puts on it.
    """
    if kind in PT_COUNTERS:
        word = PT_COUNTERS[kind][0]
    elif kind in COUNTERS:
        word = COUNTERS[kind].lower().replace("_", " ")
    else:
        return 0
    # Sunburst and bloodthirst give counters only to a permanent that entered from the stack as
    # a resolving spell (CR 702.44b) or after damage this turn, never to one that `addCard` puts
    # onto the battlefield, so their reminder text names no counters it starts with.
    oracle = re.sub(r"(?:Sunburst|Bloodthirst \d+) \([^)]*\)", "", oracle)
    # "A charge counter on it for each time it was kicked" is a count that `addCard` sets
    # to zero, as it never kicks the card, not the one counter the words "a counter" name.
    # "If this creature was kicked, it enters with" counters only a permanent that was cast.
    oracle = re.sub(r"If [^.]* was kicked[^.]*\.", "", oracle)
    # "That creature enters with a finality counter on it" is said of another creature, and so is
    # "You may cast a creature spell from your graveyard this turn. If you do, it enters with ...".
    # "If you cast it from your hand" is likewise false of a card that `addCard` puts there.
    found = re.search(
        rf"(?<!that creature )(?<!f you do, it )enters with (\w+) {re.escape(word)} counters? on (?:it|her|him)\b(?! for each| if you cast it| if you attacked)",
        oracle,
    )
    return NUMBER_WORDS.get(found.group(1), 0) if found else 0


def dungeon_choice(who: str, name: str, *, room: bool = False) -> str:
    """XMage chooses the dungeon by name and presents two rooms as a yes/no question."""
    command = "setDungeonRoomChoice" if room else "setChoice"
    return f"{command}({who}, {java_string(name)});"


def mode_choice(who: str, printed_index: int) -> str:
    """XMage numbers the printed modes from one, including costed tiers."""
    return f'setModeChoice({who}, "{printed_index + 1}");'


def trigger_order_choice(
    card: str, prefix: str, *, keyword: bool, batched: bool
) -> str:
    """The complete structured choice expected by VellumScenarioTest.chooseTriggeredAbility."""
    if keyword and prefix == "Gift":
        # XMage's gift trigger has no "its gift cost was paid" in its rule; its trigger phrase,
        # "When this permanent enters", is its own.
        return f"vellum-trigger\t{card}\ttext\tWhen this permanent enters"
    if keyword and prefix == "Prowess":
        # Prowess is paid for by nothing: XMage's rule for it starts with the keyword.
        return f"vellum-trigger\t{card}\ttext\tProwess"
    if keyword:
        return f"vellum-trigger\t{card}\tpaid\tits {prefix.lower()} cost was paid"
    mode = "batched" if batched else "text"
    return f"vellum-trigger\t{card}\t{mode}\t{prefix}"


def xmage_zone(zone: str) -> str:
    """Vellum's zone as the name of XMage's `Zone` constant, which calls exile `EXILED`."""
    return "EXILED" if zone == "Exile" else zone.upper()


# Vellum's zones as the XMage assertion that counts the cards in one.
ZONE_COUNTS: dict[str, str] = {
    "Hand": "assertHandCount",
    "Graveyard": "assertGraveyardCount",
    "Library": "assertLibraryCount",
    "Exile": "assertExileCount",
}


@dataclass(frozen=True)
class Faces:
    """What the exporter needs of a dump's cards in the store: backs, land backs, loyalty,
    defense, toughness, mana cost, Saga faces and each face's Oracle text."""

    back: dict[str, str]
    land_back: dict[str, str]
    loyalty: dict[str, int]
    mana_cost: dict[str, str]
    oracle: dict[str, str]
    toughness: dict[str, int] = field(default_factory=dict)
    sagas: set[str] = field(default_factory=set)
    defense: dict[str, int] = field(default_factory=dict)

    @staticmethod
    def load(store: Path, names: Iterable[str]) -> Faces:
        """The faces of the cards in `names`, usually `scenario_names.named_cards`' of a dump, and
        of the tokens they make."""
        back: dict[str, str] = {}
        land_back: dict[str, str] = {}
        loyalty: dict[str, int] = {}
        mana_cost: dict[str, str] = {}
        oracle: dict[str, str] = {}
        toughness: dict[str, int] = {}
        sagas: set[str] = set()
        defense: dict[str, int] = {}
        cards, tokens = named(store, names)
        for card in cards:
            faces = cast(list[Json], card["faces"])
            names = [cast(str, f["name"]) for f in faces]
            mana_cost[names[0]] = cast(str, faces[0].get("mana_cost", ""))
            for face, name in zip(faces, names):
                oracle[name] = cast(str, face.get("oracle_text", ""))
                # Each half of a split card has its own cost, which names the half's
                # flashback ability in XMage ("Flashback {1}{R}").
                if "mana_cost" in face:
                    mana_cost.setdefault(name, cast(str, face["mana_cost"]))
                subtypes = cast(str, face["type_line"]).partition(" — ")[2].split()
                if "Saga" in subtypes:
                    sagas.add(name)
                # A loyalty of X is that of the spell, so a permanent placed without
                # counters has none.
                if face.get("loyalty", "X") != "X":
                    loyalty[name] = int(cast(str, face["loyalty"]))
                if "defense" in face:
                    defense[name] = int(cast(str, face["defense"]))
                printed = cast(str, face.get("toughness", ""))
                if printed.isdigit():
                    toughness[name] = int(printed)
            if len(faces) > 1:
                back[names[0]] = names[1]
                front_land = "Land" in cast(str, faces[0]["type_line"])
                if "Land" in cast(str, faces[1]["type_line"]) and not front_land:
                    land_back[names[0]] = names[1]
        for name, (text, printed) in token_combat_facts(tokens).items():
            if name not in oracle:
                oracle[name] = text
                if printed.isdigit():
                    toughness[name] = int(printed)
        return Faces(
            back, land_back, loyalty, mana_cost, oracle, toughness, sagas, defense
        )


@dataclass
class Export:
    """One scenario as an XMage test method, or why it is unsupported."""

    card: str
    scenario: str
    method: str
    body: list[str] = field(default_factory=list)
    skipped: list[str] = field(default_factory=list)
    unsupported: str | None = None
    # The `@Seats` annotation of a game of other than two seats or a Commander game.
    seats: str | None = None


def java_string(text: str) -> str:
    """`text` as a Java string literal, in XMage's spelling: every name the exporter writes
    goes through here, so an accented card is found by XMage. A command that names a permanent
    before a tab, as an activation does, says XMage's name for it too."""
    name, tab, rest = text.partition("\t")
    name = oracle_names.renamed("xmage").get(name, name)
    return json.dumps(xmage_spelling(f"{name}{tab}{rest}"), ensure_ascii=False)


def permanent_target(ref: Json, player: Callable[[object], str]) -> str:
    """Select by index among all copies the player controls, even if only some are legal."""
    return f"permanent\t{player(ref['player'])}\t{ref['index']}\t{ref['name'] or ''}"


def class_name(card: str) -> str:
    """The generated test's class for `card`. A Java identifier can't start with a digit, so
    "70,000 Light-Years from Home" takes a `Card` prefix."""
    name = xmage_classes.card_class(card.split(" // ")[0])
    return ("Card" if name[:1].isdigit() else "") + name + "VellumTest"


def method_name(index: int, scenario: str) -> str:
    words = re.sub(r"[^A-Za-z0-9 ]", " ", scenario).split()
    body = "_".join(w.lower() for w in words)[:60].rstrip("_")
    return f"s{index:02d}_{body}"


def outcome_lines(a: Json, player: Callable[[object], str]) -> list[str]:
    """A Vellum outcome assertion as the statements that check it once the game has run. XMage
    ends a loop of mandatory actions as a draw when every player agrees, which
    `VellumScenarioTest` always does (CR 104.4b)."""
    ending = cast(Json, a["outcome"])
    if ending["ending"] == "Win":
        winner = player(ending["player"])
        return [f'org.junit.Assert.assertTrue("{winner} won", {winner}.hasWon());']
    if ending["ending"] != "Draw":
        raise Unsupported(f"a {ending['ending']} outcome assertion")
    return ['org.junit.Assert.assertTrue("a draw", currentGame.isADraw());']


def snapshot_ref(ref: Json, player: Callable[[object], str]) -> str:
    name = ref["name"]
    quoted = "null" if name is None else java_string(cast(str, name))
    zone = xmage_zone(cast(str, ref["zone"]))
    return f"snapshotObject({player(ref['player'])}, Zone.{zone}, {quoted}, {ref['index']})"


def assertion_code(a: Json, player: Callable[[object], str], cards: Cards) -> str:
    """A Vellum assertion as the XMage assertion of the same fact, about the player `who`."""
    what = cast(str, a["assert"])
    who = player(a.get("player"))
    card = cast("str | None", a.get("card"))
    if (
        what == "Count"
        and card is not None
        and a["zone"] not in ("Battlefield", "Stack")
    ):
        card = cards.printed_name(card)
    name = java_string(card) if card is not None else "null"
    count = a.get("count")
    commander = xmage_commander.commander_assertion(a, player, java_string)
    if commander is not None:
        return commander
    if what == "Life":
        return f"assertLife({who}, {a['life']})"
    if what == "Speed":
        return (
            f'org.junit.Assert.assertEquals("speed of " + {who}.getName(), {a["speed"]}, '
            f"game.getPlayer({who}.getId()).getSpeed())"
        )
    if what in ("RingLevel", "RingBearer"):
        from . import (
            xmage_ring,
        )  # It reads this module's names, so it is imported here.

        return xmage_ring.ring_assertion(a, who, name if card is not None else None)
    if what == "DayNight":
        time = cast(str, a["time"])
        if time == "neither":
            return 'org.junit.Assert.assertFalse("neither day nor night", game.hasDayNight())'
        daytime = str(time == "day").lower()
        return f'org.junit.Assert.assertTrue("it is {time}", game.checkDayNight({daytime}))'
    if what == "Designation":
        name = cast(str, a["designation"])
        if name not in DESIGNATIONS:
            raise Unsupported(f"a {name} designation")
        kind = DESIGNATIONS[name]
        return f"assertDesignation({who}, mage.designations.DesignationType.{kind}, {str(a['held']).lower()})"
    if what == "Count":
        zone = cast(str, a["zone"])
        if zone == "Battlefield":
            return f"assertOwnedOnBattlefield({who}, {name}, {count})"
        method = ZONE_COUNTS.get(zone)
        if method is None:
            raise Unsupported(f"counting {zone}")
        if card is None:
            return f"{method}({who}, {count})"
        return f"{method}({who}, {name}, {count})"
    if what == "CastAvailable":
        zone = xmage_zone(cast(str, a["zone"]))
        name = java_string(cards.printed_name(cast(str, a["card"])))
        return f"assertCastAvailable({who}, Zone.{zone}, {name}, {str(a['available']).lower()})"
    if what == "ActivationAvailable":
        name = java_string(cards.printed_name(cast(str, a["card"])))
        return (
            f"assertActivationAvailable({who}, {name}, {str(a['available']).lower()})"
        )
    if what == "Tapped":
        return f"assertTappedControlled({who}, {name}, {count})"
    if what == "TappedMana":
        return f"assertTappedManaSources({who}, {count})"
    if what == "Controls":
        return f"assertPermanentCount({who}, {name}, {count})"
    if what == "Attacking":
        return f"assertAttackingControlled({who}, {name}, {count})"
    if what == "FaceDown":
        return f"assertFaceDownControlled({who}, {name}, {count})"
    if what == "Pt":
        token = "true" if a["token"] else "false"
        return f"assertPt({who}, {name}, {token}, {a['power']}, {a['toughness']})"
    if what == "Creature":
        creature = "true" if a["creature"] else "false"
        return f"assertCreature({who}, {name}, {creature})"
    if what == "Monstrous":
        monstrous = "true" if a["monstrous"] else "false"
        return f"assertMonstrous({who}, {name}, {monstrous})"
    if what == "Subtype":
        has = "true" if a["has"] else "false"
        subtype = cast(str, a["subtype"]).upper()
        return f"assertSubtype({who}, {name}, SubType.{subtype}, {has})"
    if what == "Counters":
        kind = require_counter(
            COUNTERS, cast(str, a["kind"]), "XMage", "on a permanent"
        )
        return f"assertCountersOn({who}, {name}, CounterType.{kind}, {count})"
    if what == "PlayerCounters":
        kind = COUNTERS.get(cast(str, a["kind"]))
        if kind is None:
            raise Unsupported(f"XMage cannot check {a['kind']} counters on a player")
        return f"assertPlayerCounters({who}, CounterType.{kind}, {count}L)"
    if what == "Colors":
        zone = xmage_zone(cast(str, a["zone"]))
        colors = "".join(f", {java_string(c)}" for c in cast(list[str], a["colors"]))
        return f"assertColorsIn({who}, Zone.{zone}, {name}{colors})"
    if what == "PtIn":
        zone = xmage_zone(cast(str, a["zone"]))
        return f"assertPtIn({who}, Zone.{zone}, {name}, {a['power']}, {a['toughness']})"
    if what == "ManaValue":
        ref = cast(Json, a["object"])
        if ref["zone"] != "Battlefield":
            raise Unsupported("a mana value assertion outside the battlefield")
        return f"assertPermanentManaValue({snapshot_ref(ref, player)}, {a['value']})"
    if what == "StackObject":
        controller = player(a["controller"])
        spell = str(a["spell"]).lower()
        source = java_string(cast(str, a["name"]))
        return f"assertStackObject({a['depth']}, {controller}, {source}, {spell})"
    if what == "Stack":
        return f"assertStackSize({count})"
    if what == "Library":
        top = ", ".join(java_string(n) for n in cast(list[str], a["top"]))
        return f"assertLibraryTop({who}, {top})"
    if what == "ManaPool":
        amounts = ", ".join(map(str, cast(list[int], a["amounts"])))
        return f"assertPool({who}, {amounts})"
    if what == "Mana":
        color = MANA[cast(str, a["color"])]
        return f"assertManaPool({who}, ManaType.{color}, {a['amount']})"
    raise Unsupported(f"a {what} assertion")


IMPORTS = """\
import mage.constants.ManaType;
import mage.constants.PhaseStep;
import mage.constants.SubType;
import mage.constants.Zone;
import mage.counters.CounterType;
import org.junit.Test;
import org.mage.test.player.TestPlayer;
"""


def render_class(card: str, exports: Sequence[Export]) -> str:
    """The test class of one card's supported scenarios."""
    out = [
        f"package {PACKAGE};",
        "",
        IMPORTS,
        f"/** Vellum's scenarios for {card}, generated by `just oracle`. Do not edit. */",
        f"public class {class_name(card)} extends VellumScenarioTest {{",
    ]
    for export in exports:
        if export.unsupported is not None:
            continue
        out += [
            "",
            f"    /** {export.scenario} */",
            "    @Test",
            *([f"    {export.seats}"] if export.seats else []),
            f"    public void {export.method}() {{",
        ]
        out += [f"        {line}" for line in export.body]
        out.append("    }")
    out.append("}")
    return "\n".join(out) + "\n"


def sideboard_setup_cards(who: str, setup: Json, cards: Cards) -> Iterable[str]:
    """Place the scenario's sideboard cards outside the game."""
    for name in cast(list[str], setup.get("sideboard", [])):
        # XMage's test API cannot add to OUTSIDE, so seed its sideboard directly.
        yield "{"
        yield (
            "    mage.cards.Card outsideCard = mage.cards.repository.CardRepository.instance"
            f".findCard({java_string(cards.printed_name(name))}, true).createCard();"
        )
        yield f"    currentGame.loadCards(java.util.Collections.singleton(outsideCard), {who}.getId());"
        yield "    outsideCard.setZone(Zone.OUTSIDE, currentGame);"
        yield f"    {who}.getSideboard().add(outsideCard);"
        yield "}"


def setup_cards(entry: Json) -> Iterable[str]:
    """Every card in a scenario's setup, including the sideboards, by name."""
    for setup in cast(list[Json], cast(Json, entry["setup"])["players"]):
        for zone in ("hand", "graveyard", "exile", "library"):
            yield from cast(list[str], setup[zone])
        yield from cast(list[str], setup.get("sideboard", []))
        yield from cast(list[str], setup.get("command", []))
        for permanent in cast(list[Json], setup["battlefield"]):
            yield cast(str, permanent["card"])


def taps_others(cards: Cards) -> bool:
    """Whether a card of the scenario makes other permanents enter tapped."""
    return any(
        "enter tapped" in p for name in cards.faces for p in cards.paragraphs(name)
    )


def counts_on_entering(cards: Cards, name: str) -> bool:
    """Whether XMage's `addCard` may give the permanent `name` +1/+1 counters that depend on
    what else is in play, which Vellum's setup does not give it: its own "enters with a +1/+1
    counter on it for each ..." (Luxknight Breacher), or another card's "creatures you control
    enter with an additional +1/+1 counter" (Grumgully, the Generous)."""
    if re.search(
        r"enters with [^.]*\+1/\+1 counters? on it for each", cards.oracle.get(name, "")
    ):
        return True
    return any(
        re.search(r"enters? with (?:an|\w+) additional \+1/\+1 counters?", text)
        for text in cards.oracle.values()
    )


def battlefield_card(
    faces: Faces,
    cards: Cards,
    who: str,
    permanent: Json,
    start: str,
    index: int,
    source_alias: str | None = None,
) -> list[str]:
    """The setup commands for one permanent and the counters it starts with."""
    lines: list[str] = []
    card = cast(str, permanent["card"])
    if cards.shapes.get(card) == "Room":
        return room_card(who, java_string(card), permanent, STEPS[start])
    if permanent.get("token") and (made := xmage_token(card, cards.faces)):
        if permanent["counters"] is not None or permanent.get("sick"):
            raise Unsupported("a token that starts with counters or summoning sick")
        tapped = "true" if permanent["tapped"] else "false"
        step = f"PhaseStep.{STEPS[start]}"
        return [f"tokenAtStart({who}, {step}, {java_string(made)}, {tapped});"]
    if setup_face(permanent) and card not in faces.back:
        # A prototyped permanent is the same card with other characteristics, and no
        # command here sets one up.
        raise Unsupported(f"{card} set up on a face that is not its back face")
    name = faces.back[card] if setup_face(permanent) else card
    quoted = java_string(name)
    if permanent["counters"] is None and cards.is_formless_without_choice(name):
        # Vellum's setup makes no choice of form, so the creature is 0/0 and state-based
        # actions put it into the graveyard before the scenario's first action (CR 704.5f).
        # XMage's `addCard` would ask for a form and keep the creature.
        return [f"addCard(Zone.GRAVEYARD, {who}, {quoted});"]
    # XMage plays turn 1 from its untap step, which untaps player A's permanents.
    retap = permanent["tapped"] and who == "playerA" and start != "Untap"
    tapped = "true" if permanent["tapped"] and not retap else "false"
    counters = cast("Json | None", permanent["counters"])
    if (
        retap
        and cards.enters_stunned(name)
        and (counters or {}).get("kind")
        in (
            None,
            "Stun",
        )
    ):
        count = cast(int, counters["count"]) if counters is not None else 0
        added = java_string(f"{name}@{source_alias}") if source_alias else quoted
        return [
            f"addCard(Zone.BATTLEFIELD, {who}, {added}, 1, false);",
            f"stunAtStart({who}, PhaseStep.{STEPS[start]}, {quoted}, {count});",
        ]
    lore = (
        cast(int, counters["count"])
        if counters is not None and counters["kind"] == "Lore"
        else None
    )
    riot = re.search(r"(?m)^Riot\b", cards.oracle.get(name, "")) is not None
    saga = lore is not None or name in faces.sagas
    clear = riot or (not saga and counts_on_entering(cards, name))
    silent_alias = source_alias or (
        f"vellum_counters_{who}_{index}"
        if clear or counters is not None
        else f"vellum_tap_{who}_{index}" if retap else None
    )
    if saga:
        alias = source_alias or f"vellum_lore_{who}_{index}"
        aliased = java_string(f"{name}@{alias}")
        lines.append(f"addCard(Zone.BATTLEFIELD, {who}, {aliased}, 1, {tapped});")
        lines.append(f"setLoreAtStart({who}, {java_string(alias)}, {lore or 0});")
        if re.search(r"(?m)^Read ahead\b", cards.oracle.get(name, "")):
            # XMage's setup asks for a starting chapter; `setLoreAtStart` replaces its counters.
            lines.append(f'setChoice({who}, "X=1");')
    else:
        # The test player puts starting counters on silently by alias. XMage's
        # `addCounters` would trigger abilities before the scenario starts.
        alias = silent_alias
        added = java_string(f"{name}@{alias}") if alias else quoted
        lines.append(f"addCard(Zone.BATTLEFIELD, {who}, {added}, 1, {tapped});")
    if retap:
        lines.append(
            f"tapAtStart({who}, PhaseStep.{STEPS[start]}, {java_string(alias) if alias else quoted});"
        )
    elif not permanent["tapped"] and (
        "enters tapped" in cards.oracle.get(name, "") or taps_others(cards)
    ):
        # XMage's setup applies replacement effects to the permanents it places, as Bojuka
        # Bog's "enters tapped" and Zhao's "Nonbasic lands enter tapped", and either player's
        # may still be tapped when turn 1 starts.
        lines.append(
            f"untapAtStart(playerA, {who}, PhaseStep.{STEPS[start]}, {quoted});"
        )
    if permanent.get("sick"):
        lines.append(
            f"sickAtStart(playerA, {who}, PhaseStep.{STEPS[start]}, {quoted});"
        )
    from . import xmage_start  # It reads this module's names.

    oracle = cards.oracle.get(name, "")
    lines += xmage_start.reveal_skip(oracle, who)
    looks_at_hand = "enters, look at an opponent's hand" in oracle
    choose_type_after_look = (
        looks_at_hand and "then choose a card type other than creature" in oracle
    )
    if looks_at_hand:
        opponent = "PlayerB" if who == "playerA" else "PlayerA"
        lines.append(f"setChoice({who}, {java_string(opponent)});")
        if not choose_type_after_look:
            lines.append(f"setChoice({who}, true);")
    if choose_type_after_look:
        # XMage's card-type chooser asks no confirmation. Land is a neutral choice
        # for a setup permanent that would otherwise tax spells of its chosen type.
        lines.append(f'setChoice({who}, "Land");')
    elif cards.chooses_as_it_enters(name, "card name", "nonland card name"):
        lines.append(f"setChoice({who}, {java_string(ANOTHER_CARD)});")
    elif "cast a creature spell of the chosen type" in oracle:
        # Vellum's setup chooses no type, which pays as a type no card names does: changelings.
        lines.append(f'setChoice({who}, "Kithkin");')  # As `creature_type` does.
    elif choice := cards.skipped_enter_choice(name):
        answer = xmage_start.setup_choice(oracle, choice)
        lines.append(f"setChoice({who}, {java_string(answer)});")
    elif mode := cards.mode_chosen_as_it_enters(name):
        # XMage asks for one of the two modes; Vellum's setup chooses neither, so the test
        # player forgets the answer before any mode can do something.
        lines.append(f"setChoice({who}, {java_string(mode)});")
        lines.append(f"clearModeAtStart({who}, {quoted});")
    elif cards.enters_as_copy(name):
        lines.append(f"setChoice({who}, false);")
    elif re.search(r"(?m)^Tribute \d+\b", oracle):
        opponent = "playerB" if who == "playerA" else "playerA"
        lines.append(f"setChoice({opponent}, false);")
    elif re.search(r"(?m)^Unleash\b", oracle):
        lines.append(f"setChoice({who}, false);")
    if riot:
        # XMage applies riot as it places a setup permanent. Choose the counter so the creature
        # does not gain haste. Clear the counter before restoring the fixture's counters.
        assert alias is not None
        lines.append(f"setChoice({who}, true);")
    if clear:
        assert silent_alias is not None
        lines.append(
            f"clearPlusOneCountersAtStart({who}, {java_string(silent_alias)});"
        )
    if lore is not None:
        return lines
    kind, count = counters_to_add(faces, name, counters)
    if clear and counters is not None and kind == "PlusOne":
        # The clearing took the counters XMage's `addCard` put on too.
        count = cast(int, counters["count"])
    if count:
        assert silent_alias is not None
        lines.append(
            f"setCountersAtStart({who}, {java_string(silent_alias)}, "
            f"CounterType.{COUNTERS[kind]}, {count});"
        )
    return lines


def counters_to_add(faces: Faces, name: str, counters: Json | None) -> tuple[str, int]:
    """The kind and number of counters to add to the permanent `name` that a scenario starts
    with `counters`, beyond those XMage's `addCard` puts on it: a planeswalker's printed
    loyalty, a battle's printed defense, and the counters a permanent enters with ("enters with ten ice counters").
    """
    kind = cast(str, counters["kind"]) if counters else "Loyalty"
    if counters is not None and kind not in COUNTERS:
        raise Unsupported(f"starting {kind} counters on a permanent")
    count = cast(int, counters["count"]) if counters else 0
    oracle = faces.oracle.get(name, "")
    if counters is None:
        entered = max((entering_counters(oracle, k) for k in COUNTERS), default=0)
    elif kind == "Loyalty":
        entered = faces.loyalty.get(name, 0)
    elif kind == "Defense":
        entered = faces.defense.get(name, 0)
    else:
        entered = entering_counters(oracle, kind)
    if count < entered:
        raise Unsupported(f"{name} starts with fewer counters than it enters with")
    return kind, count - entered


# XMage selects these abilities in the cast command instead of asking which
# alternative cost to pay after the command starts.
SPELL_SUFFIX = {
    "Escape": " with Escape",
    "Overload": " with overload",
    "Awaken": " with awaken",
    "Emerge": " with emerge",
    "Mutate": " using Mutate",
    "Prototype": " using Prototype",
    "Morph": " using Morph",
    "Megamorph": " using Morph",
    "Disguise": " using Disguise",
    "Warp": " with Warp",
    "Blitz": " with Blitz",
    "Bestow": " using bestow",
    # The keyed ways (`CostKeyword`), each a spell ability of its own in XMage.
    "Spectacle": " with spectacle",
    "Surge": " with surge",
    "WebSlinging": " with Web-slinging",
    "Sneak": " with Sneak",
    "JumpStart": " with jump-start",
    "Mayhem": " with Mayhem",
    "Cleave": " with cleave",
}


@dataclass(frozen=True)
class SpellCast:
    command: str
    name: str
    # The face whose abilities the spell has. A fused spell has both faces' abilities.
    face: int | None
    costs: int


def spell_cast(cards: Cards, card: str, face: int, costs: int) -> SpellCast:
    """Select the XMage spell ability and leave the remaining costs to its choice queue."""
    name = cards.cast_face(card, face)
    costs = without_graveyard_way(costs)
    if face in (FACE_DOWN, FACE_DOWN_WARD):
        keyword = face_down_keyword(cards.casting(card))
        morph = cards.casting_bit(card, keyword, face)
        if costs and (morph is None or costs != 1 << morph):
            raise Unsupported(f"casting option {costs:#b} of face-down {card}")
        return SpellCast(name + SPELL_SUFFIX[keyword], name, face, 0)
    if (given := given_keyed(cards, card, costs)) is not None:
        keyword, _ = given
        if keyword in UNNAMED:
            # The regular spell ability opens XMage's alternative-cost menu (`cast_choices`).
            return SpellCast(name, name, face, costs)
        if keyword not in SPELL_SUFFIX:
            raise Unsupported(f"casting {card} for a given {keyword} cost")
        return SpellCast(name + SPELL_SUFFIX[keyword], name, face, 0)
    if costs in (FREE, GRANTED_HARMONIZE):
        # The regular spell ability opens XMage's alternative-cost menu. `xmage_exile` casts a
        # card that has harmonize with that ability instead.
        return SpellCast(name, name, face, costs)
    if costs == GRANTED_MAYHEM:
        return SpellCast(name + SPELL_SUFFIX["Mayhem"], name, face, 0)
    if costs & GRANTED_RETRACE == GRANTED_RETRACE or any(
        costs & (1 << cast(int, o["bit"])) and o["keyword"] in ("Retrace", "Disturb")
        for o in cards.casting(card, face)
    ):
        # XMage casts with retrace or disturb through a spell ability of its own, which this
        # exporter does not select yet.
        raise Unsupported(f"casting {card} with retrace or disturb")
    # A card's own permission to cast it from its graveyard uses the regular spell
    # ability. Escape and other alternatives select a separate ability below.
    command, costs = cards.escape_spell(name, costs)
    for option in cards.casting(card, face):
        keyword = cast(str, option["keyword"])
        mask = 1 << cast(int, option["bit"])
        if not costs & mask or (keyword != "Fuse" and keyword not in SPELL_SUFFIX):
            continue
        if costs != mask:
            raise Unsupported(f"casting option {costs:#b} of {card}")
        if keyword == "Fuse":
            printed = cards.printed_name(card)
            return SpellCast(f"fused {printed}", printed, face, 0)
        selected = face
        if keyword in FACE_DOWN_KEYWORDS:
            selected = FACE_DOWN_WARD if keyword == "Disguise" else FACE_DOWN
        return SpellCast(name + SPELL_SUFFIX[keyword], name, selected, 0)
    return SpellCast(command, name, face, costs)


def return_cost_choice(who: str, card: str) -> str:
    """XMage's return cost uses the choice queue because paying it does not target."""
    return f"setChoice({who}, {java_string(card)});"


def activate_on_stack(at: str, who: str, text: str, spell: str | None) -> str:
    """Schedules an activation after the named spell is on the stack, if required."""
    args = f"{at}, {who}, {java_string(text)}"
    if spell is not None:
        args += f", TestPlayer.NO_TARGET, {java_string(spell)}"
    return f"activateAbility({args});"


# "Morph—Reveal a white card in your hand."
REVEAL_TO_TURN_UP: re.Pattern[str] = re.compile(
    r"^Morph—(Reveal an? \w+ card in your hand)\.", re.M
)


def turn_face_up_rule(cards: Cards, card: str, printed: str, morphed: bool) -> str:
    """The special action XMage offers to turn a permanent face up."""
    if not morphed:
        return f"{printed}: Turn"
    for option in cards.casting(card):
        if option["keyword"] not in FACE_DOWN_KEYWORDS:
            continue
        cost = cast(Json, option.get("turn_up", {}))
        parts = cast(list[Json], cost.get("parts", []))
        if not parts and "mana" in cost:
            return f"{cost['mana']}: Turn"
        if (
            len(parts) == 1
            and "mana" not in cost
            and parts[0]
            == {
                "action": "Discard",
                "of": "Chosen",
                "zone": "Hand",
                "count": 1,
            }
        ):
            return "Discard a card: Turn"
        # XMage names the ability with the cost as the card prints it.
        revealed = REVEAL_TO_TURN_UP.search(cards.oracle.get(card, ""))
        if (
            revealed is not None
            and len(parts) == 1
            and "mana" not in cost
            and parts[0].get("action") == "Reveal"
        ):
            return f"{revealed[1]}: Turn"
    raise Unsupported(f"paying {card}'s morph cost")


def at_start(
    setup: Json, first_turn: int, player: Callable[[object], str]
) -> list[str]:
    """The lines that set what the setup gives the table as its start step begins: the day or
    night and each player's speed (`xmage_start`), and each player's Ring emblem and
    Ring-bearer (`xmage_ring.ring_setup`).
    """
    from . import xmage_ring, xmage_start  # They read this module's names.

    return (
        xmage_start.day_night_setup(setup, first_turn)
        + xmage_start.speed_setup(setup, first_turn, player)
        + xmage_ring.ring_setup(setup, first_turn, player)
    )
