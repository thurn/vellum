//! The total power of creatures that died this turn, a creature that changes sides and attacks its
//! former controller, and combat damage that a creature deals to its owner.
//!
//! As [CR 508.4] says, "if an effect states that a creature is attacking, its controller chooses
//! which defending player, planeswalker a defending player controls, or battle a defending player
//! protects it's attacking (unless the effect has already specified). Such creatures are
//! “attacking” but, for the purposes of trigger events and effects, they never “attacked.”"
//!
//! [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{Action, ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA, attacks};
use crate::{names, props};

const GENESIS: &str = names::GENESIS_OF_THE_DALEKS;
const SHUTTLE: &str = names::MIDNIGHT_CRUSADER_SHUTTLE;
const BEAST: &str = names::THE_BEAST_DEATHLESS_PRINCE;
const DALEK: &str = "Dalek Token";
/// A 2/2 with every creature type, Dalek among them, and a 1/1 artifact creature. The oracles can't begin with a
/// token on the battlefield.
const CHANGELING: &str = names::WOODLAND_CHANGELING;
const AUTOMATON: &str = names::UNIVERSAL_AUTOMATON;
const BOLT: &str = names::LIGHTNING_BOLT;
const TREASON: &str = names::ACT_OF_TREASON;
const PILOT: &str = names::COLOSSAL_DREADMAW;
const RAIDER: &str = names::HELLRIDER;
const WALL: &str = names::WALL_OF_OMENS;
const BEARS: &str = props::GREEN_CREATURE.card;
const VANILLA: &str = props::VANILLA.card;

const fn options(player: Player, n: u64) -> Action {
    player.answers(DecisionKind::Mode, Pick::Number { n })
}

/// Genesis of the Daleks before its fourth chapter, at the draw step before it.
const LAST_CHAPTER: Permanent = Permanent::new(GENESIS).counters(CounterKind::Lore, 3);

const GENESIS_SCENARIOS: &[Scenario] = &[
    Scenario::new("the three Dalek tokens of the third chapter are destroyed by the fourth")
        .permanents(
            P0,
            &[Permanent::new(GENESIS).counters(CounterKind::Lore, 2)],
        )
        .library(P0, &[names::ISLAND; 5])
        .library(P1, &[names::ISLAND; 5])
        .at(3, P0, TurnStep::Upkeep)
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.controls(DALEK, 3),
            advance_to(5, TurnStep::PrecombatMain),
            Resolve,
            THEM.deciding(DecisionKind::Mode, 2),
            options(THEM, 0),
            ME.controls(DALEK, 0),
            THEM.life(11),
            ME.life(20),
            ME.has(Zone::Graveyard, GENESIS, 1),
        ]),
    Scenario::new("a Dalek that died earlier in the turn counts beside the one destroyed now")
        .interaction(&[BOLT, CHANGELING])
        .permanents(
            P0,
            &[
                LAST_CHAPTER,
                Permanent::new(names::MOUNTAIN),
                Permanent::new(CHANGELING),
                Permanent::new(CHANGELING),
            ],
        )
        .permanents(
            P1,
            &[Permanent::new(names::MOUNTAIN), Permanent::new(BEARS)],
        )
        .hand(P1, &[BOLT])
        .at(3, P0, TurnStep::Draw)
        .actions(&[
            advance_to(3, TurnStep::Draw),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(CHANGELING),
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            options(THEM, 0),
            ME.controls(CHANGELING, 0),
            THEM.life(16),
        ]),
    Scenario::new("an indestructible Dalek stays and adds no power")
        .interaction(&[names::DARKSTEEL_FORGE, AUTOMATON])
        .permanents(
            P0,
            &[
                LAST_CHAPTER,
                Permanent::new(names::DARKSTEEL_FORGE),
                Permanent::new(AUTOMATON),
            ],
        )
        .at(3, P0, TurnStep::Draw)
        .actions(&[
            advance_to(3, TurnStep::Draw),
            ME.passes(),
            Resolve,
            options(THEM, 0),
            ME.controls(AUTOMATON, 1),
            THEM.life(20),
        ]),
    Scenario::new("the other option destroys every creature that is no Dalek")
        .interaction(&[CHANGELING])
        .permanents(
            P0,
            &[
                LAST_CHAPTER,
                Permanent::new(VANILLA),
                Permanent::new(CHANGELING),
            ],
        )
        .battlefield(P1, &[BEARS])
        .at(3, P0, TurnStep::Draw)
        .actions(&[
            advance_to(3, TurnStep::Draw),
            ME.passes(),
            Resolve,
            options(THEM, 1),
            ME.controls(CHANGELING, 1),
            ME.has(Zone::Graveyard, VANILLA, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.life(20),
        ]),
    POD.titled("one opponent chooses and both lose life equal to the Daleks' power")
        .interaction(&[ADELINE, URZA, REKI, CHANGELING])
        .permanents(P0, &[LAST_CHAPTER, Permanent::new(CHANGELING)])
        .at(4, P0, TurnStep::Upkeep)
        .actions(&[
            advance_to(4, TurnStep::Draw),
            Player(P0).passes(),
            Player(P0).targets_player(Player(P2)),
            Resolve,
            options(Player(P2), 0),
            Player(P0).life(40),
            Player(P1).life(38),
            Player(P2).life(38),
        ]),
];

/// Midnight Crusader Shuttle, crewed by [`PILOT`], attacks.
const RIDE: [Action; 5] = [
    ME.activates(SHUTTLE, 1),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(SHUTTLE),
];

const SHUTTLE_SCENARIOS: &[Scenario] = &[
    Scenario::new("the defending player chooses to sacrifice a creature of their choice")
        .interaction(&[PILOT])
        .battlefield(P0, &[SHUTTLE, PILOT])
        .battlefield(P1, &[BEARS, VANILLA])
        .actions(&[
            RIDE[0],
            RIDE[1],
            RIDE[2],
            RIDE[3],
            RIDE[4],
            Resolve,
            THEM.deciding(DecisionKind::Mode, 2),
            options(THEM, 0),
            THEM.picks(BEARS),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.controls(VANILLA, 1),
            stack(0),
        ]),
    Scenario::new("a creature with defender is taken, attacks its former controller and returns")
        .interaction(&[PILOT, WALL])
        .battlefield(P0, &[SHUTTLE, PILOT])
        .permanents(P1, &[Permanent::new(WALL), Permanent::new(BEARS).tapped()])
        .actions(&[
            RIDE[0],
            RIDE[1],
            RIDE[2],
            RIDE[3],
            RIDE[4],
            Resolve,
            options(THEM, 1),
            ME.picks(WALL),
            advance_to(1, TurnStep::CombatDamage),
            ME.controls(WALL, 1),
            ME.tapped(WALL, 1),
            ME.attacking(WALL, 1),
            ME.attacking(SHUTTLE, 1),
            THEM.controls(BEARS, 1),
            stack(0),
            advance_to(2, TurnStep::Upkeep),
            THEM.controls(WALL, 1),
            ME.controls(WALL, 0),
        ]),
    // Hellrider's "Whenever a creature you control attacks" triggers for the two attackers that
    // were declared, and not for the creature taken.
    Scenario::new("a creature taken beside two attackers deals damage and never attacked")
        .interaction(&[PILOT, RAIDER])
        .battlefield(P0, &[SHUTTLE, PILOT, RAIDER])
        .battlefield(P1, &[BEARS])
        .actions(&[
            RIDE[0],
            ME.picks(PILOT),
            RIDE[1],
            RIDE[2],
            RIDE[3],
            RIDE[4],
            ME.attacks_with(RAIDER),
            ME.chooses(DecisionKind::TriggerOrder, SHUTTLE),
            ME.chooses(DecisionKind::TriggerOrder, RAIDER),
            Resolve,
            Resolve,
            Resolve,
            options(THEM, 1),
            ME.attacking(BEARS, 1),
            stack(0),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(10),
        ]),
    Scenario::new("a defending player with no creature chooses that one be taken, and nothing is")
        .interaction(&[PILOT])
        .battlefield(P0, &[SHUTTLE, PILOT])
        .actions(&[
            RIDE[0],
            RIDE[1],
            RIDE[2],
            RIDE[3],
            RIDE[4],
            Resolve,
            THEM.deciding(DecisionKind::Mode, 2),
            options(THEM, 1),
            ME.attacking(SHUTTLE, 1),
            stack(0),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(17),
        ]),
    POD.titled("the creature taken attacks the defending one of two opponents")
        .interaction(&[ADELINE, URZA, REKI, PILOT])
        .battlefield(P0, &[SHUTTLE, PILOT])
        .battlefield(P1, &[names::HILL_GIANT])
        .battlefield(P2, &[names::GRIZZLY_BEARS])
        .actions(&[
            RIDE[0],
            RIDE[1],
            RIDE[2],
            RIDE[3],
            RIDE[4],
            attacks(Player(P0), Player(P2)),
            Resolve,
            options(Player(P2), 1),
            Player(P0).attacking(names::GRIZZLY_BEARS, 1),
            Player(P1).controls(names::HILL_GIANT, 1),
            advance_to(1, TurnStep::CombatDamage),
            Player(P1).life(40),
            Player(P2).life(35),
        ]),
];

/// Casting The Beast steals the creature that attacks its owner.
const BEAST_MANA: &[&str] = &[names::SWAMP, names::SWAMP, names::MOUNTAIN, names::MOUNTAIN];

const BEAST_SCENARIOS: &[Scenario] = &[
    Scenario::new("a stolen creature damages its owner: a stun counter goes and a card is drawn")
        .battlefield(P0, BEAST_MANA)
        .hand(P0, &[BEAST])
        .library(P0, &[names::ISLAND, names::PLAINS])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(BEAST),
            Resolve,
            ME.controls(BEARS, 1),
            Resolve,
            ME.counters(BEAST, CounterKind::Stun, 6),
            ME.tapped(BEAST, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(18),
            Resolve,
            ME.counters(BEAST, CounterKind::Stun, 5),
            ME.tapped(BEAST, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("without a stun counter The Beast untaps as the card is drawn")
        .interaction(&[TREASON])
        .permanents(
            P0,
            &[
                Permanent::new(BEAST).tapped(),
                Permanent::new(names::MOUNTAIN),
                Permanent::new(names::MOUNTAIN),
                Permanent::new(names::MOUNTAIN),
            ],
        )
        .hand(P0, &[TREASON])
        .library(P0, &[names::ISLAND, names::PLAINS])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(TREASON),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.tapped(BEAST, 0),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("a creature that damages a player who does not own it draws no card")
        .battlefield(P0, &[BEAST, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::CombatDamage),
            stack(0),
            THEM.life(18),
            ME.has_cards(Zone::Hand, 0),
        ]),
    POD.titled("a stolen creature damages the opponent who does not own it")
        .interaction(&[ADELINE, URZA, REKI])
        .battlefield(P0, BEAST_MANA)
        .hand(P0, &[BEAST])
        .battlefield(P1, &[names::GRIZZLY_BEARS])
        .actions(&[
            Player(P0).casts(BEAST),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(names::GRIZZLY_BEARS),
            attacks(Player(P0), Player(P2)),
            advance_to(1, TurnStep::CombatDamage),
            stack(0),
            Player(P2).life(38),
            Player(P0).counters(BEAST, CounterKind::Stun, 6),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GENESIS, GENESIS_SCENARIOS),
    (SHUTTLE, SHUTTLE_SCENARIOS),
    (BEAST, BEAST_SCENARIOS),
];
