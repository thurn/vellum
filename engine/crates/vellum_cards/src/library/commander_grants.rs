//! Abilities that "commander creatures you own" have, where the ability replaces an event, is
//! activated, or asks about the turn. The grant follows who owns the commander, and "you" in the
//! granted ability is who controls it now ([CR 109.5]).
//!
//! [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const CULTIST: &str = names::DRAGON_CULTIST;
const HAUNTED: &str = names::HAUNTED_ONE;
const CHEF: &str = names::MASTER_CHEF;
const HERITAGE: &str = names::NOBLE_HERITAGE;
const SCION: &str = names::SCION_OF_HALASTER;
const URCHIN: &str = names::STREET_URCHIN;
const BRAWLER: &str = names::TAVERN_BRAWLER;

const RAGE: &str = names::TEMUR_BATTLE_RAGE;
const BOLT: &str = names::LIGHTNING_BOLT;
const THREATEN: &str = names::THREATEN;
const UNSUMMON: &str = names::UNSUMMON;
const LIVING_DEATH: &str = names::LIVING_DEATH;
const THINK: &str = names::THINK_TWICE;
const WURM: &str = names::CRAW_WURM;
const ELVES: &str = names::LLANOWAR_ELVES;
const MYSTIC: &str = names::ELVISH_MYSTIC;

const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;

/// Player 0's commander, a 2/1, and the commanders of players 1 (a 3/1 flier) and 2 (a 2/2).
const MINE: &str = props::VANILLA.card;
const THEIRS: &str = props::FLIER.card;
const THIRDS: &str = props::GREEN_CREATURE.card;
/// A 3/3 with no abilities, which is nobody's commander.
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
/// An artifact creature with 0 power, and an artifact that is no creature.
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const EQUIPMENT: &str = props::EQUIPMENT.card;

const DRAGON: &str = "Dragon Token";
const PLUS: CounterKind = CounterKind::PlusOne;
const THIRD: Player = Player(P2);

const ATTACKS_THEM: Action = ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 });

/// A three-seat Commander game in player 0's first main phase, with the other players' commanders in
/// their command zones.
const POD: Scenario = Scenario::new("pod")
    .seats(3)
    .format(GameFormat::Commander)
    .at(1, P0, TurnStep::PrecombatMain)
    .command_zone(P1, &[THEIRS])
    .command_zone(P2, &[THIRDS])
    .library(P0, &[ISLAND; 8])
    .library(P1, &[PLAINS; 8])
    .library(P2, &[FOREST; 8]);

/// [`POD`] with player 0's commander on the battlefield, or wherever the scenario puts it.
const LED: Scenario = POD.commander(P0, MINE);

const CULTISTS: &[Scenario] = &[
    // "If an attacking 3/3 creature with double strike deals 3 damage to one blocker in the first
    // combat damage step and 3 damage to another blocker in the second combat damage step, then it
    // has dealt a total of 6 damage" (ruling).
    LED.titled("Dragon Cultist adds up what one source dealt in two combat damage steps")
        .interaction(&[RAGE])
        .battlefield(P0, &[MINE, CULTIST, WOLF, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[RAGE])
        .actions(&[
            ME.casts(RAGE),
            ME.targets(WOLF),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WOLF),
            ATTACKS_THEM,
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            THEM.life(34),
            Resolve,
            ME.controls(DRAGON, 1),
        ]),
    LED.titled("Dragon Cultist makes nothing for two sources that dealt 3 each")
        .interaction(&[BOLT])
        .battlefield(P0, &[MINE, CULTIST, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BOLT, BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(34),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            stack(0),
        ]),
    // "You need to control the source that dealt damage only at the time that the damage was
    // dealt." (ruling)
    LED.titled("Dragon Cultist counts a source that has left the battlefield")
        .interaction(&[RAGE, UNSUMMON])
        .battlefield(P0, &[MINE, CULTIST, WOLF, MOUNTAIN, MOUNTAIN, ISLAND])
        .hand(P0, &[RAGE, UNSUMMON])
        .actions(&[
            ME.casts(RAGE),
            ME.targets(WOLF),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WOLF),
            ATTACKS_THEM,
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(UNSUMMON),
            ME.targets(WOLF),
            Resolve,
            ME.has(Zone::Hand, WOLF, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(DRAGON, 1),
        ]),
    // The Wurm dealt its 6 damage under player 1's control, so controlling it later is not enough.
    LED.titled("Dragon Cultist ignores what a creature dealt before its controller stole it")
        .interaction(&[WURM, THREATEN])
        .battlefield(P0, &[MINE, CULTIST, WOLF, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[WURM])
        .hand(P0, &[THREATEN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WOLF),
            ATTACKS_THEM,
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, WURM),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Graveyard, WOLF, 1),
            ME.casts(THREATEN),
            ME.targets(WURM),
            Resolve,
            ME.controls(WURM, 1),
            advance_to(1, TurnStep::End),
            stack(0),
        ]),
    LED.titled("two commanders with Dragon Cultist's ability each make a Dragon")
        .interaction(&[RAGE])
        .commander(P0, THOPTER)
        .battlefield(P0, &[MINE, THOPTER, CULTIST, WOLF, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[RAGE])
        .actions(&[
            ME.casts(RAGE),
            ME.targets(WOLF),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WOLF),
            ATTACKS_THEM,
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.passes(),
            ME.chooses(DecisionKind::TriggerOrder, MINE),
            Resolve,
            Resolve,
            ME.controls(DRAGON, 2),
        ]),
];

const HAUNTS: &[Scenario] = &[
    POD.titled("Haunted One helps the tapped commander and those that share a type with it")
        .interaction(&[ELVES, MYSTIC, BOLT])
        .commander(P0, ELVES)
        .battlefield(P0, &[ELVES, HAUNTED, MYSTIC, WOLF, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELVES),
            ATTACKS_THEM,
            ME.done_attacking(),
            Resolve,
            ME.pt(ELVES, 3, 1),
            ME.pt(MYSTIC, 3, 1),
            ME.pt(WOLF, 3, 3),
            ME.casts(BOLT),
            ME.targets(MYSTIC),
            Resolve,
            Resolve,
            ME.counters(MYSTIC, PLUS, 1),
            ME.pt(MYSTIC, 2, 2),
        ]),
    // What the commander shares is read as it last existed on the battlefield (CR 608.2h).
    POD.titled("Haunted One still helps the others when the tapped commander dies in response")
        .interaction(&[ELVES, MYSTIC, BOLT])
        .commander(P0, ELVES)
        .battlefield(P0, &[ELVES, HAUNTED, MYSTIC, WOLF, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELVES),
            ATTACKS_THEM,
            ME.done_attacking(),
            ME.casts(BOLT),
            ME.targets(ELVES),
            Resolve,
            ME.no(),
            Resolve,
            ME.pt(MYSTIC, 3, 1),
            ME.pt(WOLF, 3, 3),
        ]),
];

const CHEFS: &[Scenario] = &[
    POD.titled("Master Chef gives the entering commander one counter and a later creature one")
        .command_zone(P0, &[MINE])
        .battlefield(P0, &[CHEF, FOREST, FOREST, FOREST, PLAINS, ISLAND, ISLAND])
        .hand(P0, &[WOLF])
        .actions(&[
            ME.casts(MINE),
            Resolve,
            ME.counters(MINE, PLUS, 1),
            ME.casts(WOLF),
            Resolve,
            ME.counters(WOLF, PLUS, 1),
            ME.counters(MINE, PLUS, 1),
        ]),
    POD.titled("Master Chef gives nothing to a creature while the commander is away")
        .command_zone(P0, &[MINE])
        .battlefield(P0, &[CHEF, FOREST, PLAINS])
        .hand(P0, &[WOLF])
        .actions(&[ME.casts(WOLF), Resolve, ME.counters(WOLF, PLUS, 0)]),
    // "If your commander is entering the battlefield at the same time as other creatures, it will
    // enter the battlefield with an additional +1/+1 counter, but the other creatures will not."
    LED.titled("a commander that enters beside another creature gives the other no counter")
        .interaction(&[LIVING_DEATH])
        .battlefield(P0, &[CHEF, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[MINE, WOLF])
        .hand(P0, &[LIVING_DEATH])
        .actions(&[
            // Its commander stays in the graveyard.
            ME.no(),
            ME.casts(LIVING_DEATH),
            Resolve,
            ME.counters(MINE, PLUS, 1),
            ME.counters(WOLF, PLUS, 0),
        ]),
    // The grant follows the owner, and "creatures you control" its controller.
    POD.titled("a stolen commander gives Master Chef's counters to who controls it")
        .interaction(&[THREATEN])
        .command_zone(P0, &[MINE])
        .command_zone(P1, &[])
        .commander(P1, THEIRS)
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST, PLAINS])
        .battlefield(P1, &[THEIRS, CHEF])
        .hand(P0, &[THREATEN, WOLF])
        .actions(&[
            ME.casts(THREATEN),
            Resolve,
            ME.controls(THEIRS, 1),
            ME.casts(WOLF),
            Resolve,
            ME.counters(WOLF, PLUS, 1),
        ]),
];

const HERITAGES: &[Scenario] = &[LED
    .titled("Noble Heritage protects from only the opponent who put counters")
    .interaction(&[BOLT])
    .battlefield(P0, &[MINE, HERITAGE])
    .battlefield(P1, &[WOLF, MOUNTAIN, MOUNTAIN])
    .battlefield(P2, &[THOPTER, MOUNTAIN])
    .hand(P1, &[BOLT])
    .hand(P2, &[BOLT])
    .at(3, P2, TurnStep::End)
    .actions(&[
        advance_to(4, TurnStep::Upkeep),
        Resolve,
        ME.yes(),
        THEM.yes(),
        THIRD.no(),
        ME.counters(MINE, PLUS, 2),
        THEM.counters(WOLF, PLUS, 2),
        THIRD.counters(THOPTER, PLUS, 0),
        THEM.casts(BOLT),
        // Two players and three creatures: not the player who is protected.
        THEM.deciding(DecisionKind::Target, 5),
        THEM.targets_player(THIRD),
        Resolve,
        THIRD.life(37),
        ME.passes(),
        THIRD.casts(BOLT),
        THIRD.deciding(DecisionKind::Target, 6),
        THIRD.targets_player(ME),
        ME.life(37),
    ])];

const SCIONS: &[Scenario] = &[
    LED.titled("Scion of Halaster replaces the draw step's draw and not the next one")
        .interaction(&[THINK])
        .battlefield(P0, &[MINE, SCION, ISLAND, ISLAND])
        .hand(P0, &[THINK])
        .library(P0, &[SWAMP, FOREST, PLAINS, PLAINS, PLAINS])
        .at(3, P2, TurnStep::End)
        .actions(&[
            advance_to(4, TurnStep::Upkeep),
            ME.passes(),
            ME.picks(SWAMP),
            ME.has(Zone::Graveyard, SWAMP, 1),
            ME.has(Zone::Hand, FOREST, 1),
            ME.has(Zone::Hand, PLAINS, 0),
            ME.casts(THINK),
            Resolve,
            ME.has(Zone::Hand, PLAINS, 1),
            ME.has(Zone::Graveyard, PLAINS, 0),
        ]),
    LED.titled("a draw in the upkeep uses up Scion of Halaster for the draw step")
        .interaction(&[THINK])
        .battlefield(P0, &[MINE, SCION, ISLAND, ISLAND])
        .hand(P0, &[THINK])
        .library(P0, &[SWAMP, FOREST, PLAINS, PLAINS, PLAINS])
        .at(3, P2, TurnStep::End)
        .actions(&[
            advance_to(4, TurnStep::Upkeep),
            ME.casts(THINK),
            Resolve,
            ME.picks(FOREST),
            ME.has(Zone::Graveyard, FOREST, 1),
            ME.has(Zone::Hand, SWAMP, 1),
            advance_to(4, TurnStep::PrecombatMain),
            ME.has(Zone::Hand, PLAINS, 1),
            ME.has(Zone::Graveyard, PLAINS, 0),
        ]),
    LED.titled("two commanders with Scion of Halaster's ability both replace the first draw")
        .commander(P0, THOPTER)
        .battlefield(P0, &[MINE, THOPTER, SCION])
        .library(P0, &[SWAMP, FOREST, MOUNTAIN, PLAINS, PLAINS])
        .at(3, P2, TurnStep::End)
        .actions(&[
            advance_to(4, TurnStep::Upkeep),
            ME.passes(),
            ME.picks(SWAMP),
            ME.picks(FOREST),
            ME.has(Zone::Graveyard, SWAMP, 1),
            ME.has(Zone::Graveyard, FOREST, 1),
            ME.has(Zone::Hand, MOUNTAIN, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
];

const URCHINS: &[Scenario] = &[
    LED.titled("Street Urchin can't sacrifice the commander itself, but an artifact will do")
        .battlefield(P0, &[MINE, URCHIN, EQUIPMENT, MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.activates_granted(MINE, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(39),
            ME.has(Zone::Graveyard, EQUIPMENT, 1),
            ME.controls(MINE, 1),
            ME.can_activate(MINE, false),
        ]),
    // "If your commander is an artifact creature, you may sacrifice it to pay the cost of this
    // ability." (ruling)
    POD.titled("an artifact creature commander may be sacrificed to its own Street Urchin ability")
        .commander(P0, THOPTER)
        .battlefield(P0, &[THOPTER, URCHIN, MOUNTAIN])
        .actions(&[
            ME.activates_granted(THOPTER, 0),
            ME.targets_player(THEM),
            ME.controls(THOPTER, 0),
            ME.no(),
            Resolve,
            THEM.life(39),
        ]),
];

const BRAWLERS: &[Scenario] = &[LED
    .titled("Tavern Brawler gives the exiled card's mana value and lets it be played")
    .battlefield(P0, &[MINE, BRAWLER, FOREST, PLAINS])
    .library(P0, &[WOLF, ISLAND, ISLAND])
    .at(3, P2, TurnStep::End)
    .actions(&[
        advance_to(4, TurnStep::Upkeep),
        Resolve,
        ME.has(Zone::Exile, WOLF, 1),
        ME.pt(MINE, 4, 1),
        advance_to(4, TurnStep::PrecombatMain),
        ME.casts(WOLF),
        Resolve,
        ME.controls(WOLF, 1),
    ])];

/// This module's scenarios by the card whose grant they show.
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CULTIST, CULTISTS),
    (HAUNTED, HAUNTS),
    (CHEF, CHEFS),
    (HERITAGE, HERITAGES),
    (SCION, SCIONS),
    (URCHIN, URCHINS),
    (BRAWLER, BRAWLERS),
];
