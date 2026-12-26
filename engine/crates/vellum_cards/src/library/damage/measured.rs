//! Damage equal to a creature's toughness
//! ([`vellum_card::Trigger::deals_damage_equal_to_toughness`]), and an amount added for the rest
//! of the turn to the noncombat damage of a player's sources
//! ([`vellum_card::Effect::ReplaceDamage`] with [`vellum_card::Rewrite::PlusAmount`]), or a fixed
//! one to all the damage of the sources of a color ([`vellum_card::Rewrite::Plus`]).

use vellum_engine::{DecisionKind, TurnStep, Zone, state::CounterKind};
use vellum_scenario::{P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::library::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::names;

pub const TAII: &str = names::TAII_WAKEEN_PERFECT_SHOT;
pub const FLAME: &str = names::THE_FLAME_OF_KELD;
const BEARS: &str = names::GRIZZLY_BEARS;
const SHOCK: &str = names::SHOCK;
const BOLT: &str = names::LIGHTNING_BOLT;
const FANATIC: &str = names::MOGG_FANATIC;
const SORCERER: &str = names::PRODIGAL_SORCERER;
const GIANT: &str = names::HILL_GIANT;
const ANGEL: &str = names::SERRA_ANGEL;
const BALL: &str = names::BALL_LIGHTNING;
const TREASON: &str = names::ACT_OF_TREASON;
const PYROCLASM: &str = names::PYROCLASM;
const MOUNTAIN: &str = names::MOUNTAIN;
const LIBRARY: [&str; 3] = [names::ISLAND; 3];

/// What is compared is the damage dealt, not the damage left to deal, and
/// not lethal damage. A source that was sacrificed to deal its damage is still "a source you
/// control", and an added amount counts.
pub const EQUAL_TO_TOUGHNESS: &[Scenario] = &[
    Scenario::new("Taii Wakeen draws for 2 damage to a creature with toughness 2")
        .interaction(&[SHOCK])
        .battlefield(P0, &[TAII, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[SHOCK])
        .library(P0, &LIBRARY)
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Taii Wakeen draws nothing for 3 damage to a creature with toughness 2")
        .interaction(&[BOLT])
        .battlefield(P0, &[TAII, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[BOLT])
        .library(P0, &LIBRARY)
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            stack(0),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Taii Wakeen ignores the damage already marked on a creature")
        .interaction(&[SHOCK, FANATIC, names::HILL_GIANT])
        .battlefield(P0, &[TAII, FANATIC, MOUNTAIN])
        .battlefield(P1, &[names::HILL_GIANT])
        .hand(P0, &[SHOCK])
        .library(P0, &LIBRARY)
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(names::HILL_GIANT),
            Resolve,
            ME.activates(FANATIC, 0),
            ME.targets(names::HILL_GIANT),
            Resolve,
            THEM.has(Zone::Graveyard, names::HILL_GIANT, 1),
            stack(0),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Taii Wakeen draws for the damage of a creature sacrificed to deal it")
        .interaction(&[FANATIC, names::LLANOWAR_ELVES])
        .battlefield(P0, &[TAII, FANATIC])
        .battlefield(P1, &[names::LLANOWAR_ELVES])
        .library(P0, &LIBRARY)
        .actions(&[
            ME.activates(FANATIC, 0),
            ME.targets(names::LLANOWAR_ELVES),
            Resolve,
            THEM.has(Zone::Graveyard, names::LLANOWAR_ELVES, 1),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Taii Wakeen draws nothing for an opponent's damage")
        .interaction(&[SHOCK])
        .battlefield(P0, &[TAII, BEARS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[SHOCK])
        .library(P0, &LIBRARY)
        .actions(&[
            ME.passes(),
            THEM.casts(SHOCK),
            THEM.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            stack(0),
        ]),
];

/// "The value of that variable is determined only once, on resolution" ([CR 611.2d]), and the
/// effect lasts for the turn, for noncombat damage alone.
///
/// [CR 611.2d]: https://yawgatog.com/resources/magic-rules/#R6112d
pub const PLUS_X_THIS_TURN: &[Scenario] = &[
    Scenario::new("Taii Wakeen adds X to the damage of each source this turn")
        .interaction(&[SHOCK])
        .battlefield(
            P0,
            &[
                TAII, BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[SHOCK, SHOCK, SHOCK])
        .library(P0, &LIBRARY)
        .library(P1, &LIBRARY)
        .actions(&[
            ME.activates(TAII, 1),
            ME.answers(DecisionKind::X, Pick::Number { n: 2 }),
            Resolve,
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(14),
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(12),
        ]),
    Scenario::new("Taii Wakeen draws when the added damage makes it equal the toughness")
        .interaction(&[FANATIC])
        .battlefield(P0, &[TAII, FANATIC, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .library(P0, &LIBRARY)
        .actions(&[
            ME.activates(TAII, 1),
            ME.answers(DecisionKind::X, Pick::Number { n: 1 }),
            Resolve,
            ME.activates(FANATIC, 0),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// The Flame of Keld with two lore counters, whose third chapter triggers in its controller's
/// next turn.
const LAST_CHAPTER: Permanent = Permanent::new(FLAME).counters(CounterKind::Lore, 2);
const SIX: [&str; 6] = [names::ISLAND; 6];

/// "If a red source you control would deal damage to a permanent or player this turn, it deals
/// that much damage plus 2 to that permanent or player instead." Each source is read as it would
/// deal damage, its controller's own side is dealt more too, each permanent or player gets its
/// own 2, and the effect outlasts the Saga until the turn ends (see CR 614.1a and CR 611.2a).
pub const PLUS_TWO_THIS_TURN: &[Scenario] = &[
    Scenario::new("The Flame of Keld adds 2 to the damage of your red sources until end of turn")
        .interaction(&[BOLT, SHOCK, FANATIC, SORCERER])
        .at(2, P1, TurnStep::End)
        .permanents(
            P0,
            &[
                LAST_CHAPTER,
                Permanent::new(FANATIC),
                Permanent::new(SORCERER),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P0, &[BOLT, BOLT, BOLT, SHOCK])
        .library(P0, &SIX)
        .library(P1, &SIX)
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.controls(FLAME, 0),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(15),
            ME.casts(SHOCK),
            ME.targets_player(ME),
            Resolve,
            ME.life(16),
            ME.activates(FANATIC, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(12),
            // A blue source.
            ME.activates(SORCERER, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(11),
            advance_to(4, TurnStep::Upkeep),
            THEM.passes(),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(8),
        ]),
    Scenario::new("The Flame of Keld adds 2 to the damage of a red creature you take later")
        .interaction(&[GIANT, TREASON])
        .at(2, P1, TurnStep::End)
        .permanents(
            P0,
            &[
                LAST_CHAPTER,
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .battlefield(P1, &[GIANT])
        .hand(P0, &[TREASON])
        .library(P0, &SIX)
        .library(P1, &SIX)
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.casts(TREASON),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(15),
        ]),
    Scenario::new("The Flame of Keld adds 2 for each creature, and none for an opponent's source")
        .interaction(&[ANGEL, PYROCLASM, SHOCK])
        .at(2, P1, TurnStep::End)
        .permanents(
            P0,
            &[
                LAST_CHAPTER,
                Permanent::new(ANGEL),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .battlefield(P1, &[ANGEL, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[PYROCLASM])
        .hand(P1, &[SHOCK, SHOCK])
        .library(P0, &SIX)
        .library(P1, &SIX)
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.casts(PYROCLASM),
            Resolve,
            ME.has(Zone::Graveyard, ANGEL, 1),
            THEM.has(Zone::Graveyard, ANGEL, 1),
            ME.passes(),
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            Resolve,
            ME.life(18),
        ]),
    // 2 of the 6 damage goes to the Bears and 4 to the player, and each is then 2 more.
    Scenario::new("The Flame of Keld adds 2 to each part of a trampler's damage")
        .interaction(&[BALL])
        .at(2, P1, TurnStep::End)
        .permanents(
            P0,
            &[
                LAST_CHAPTER,
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .battlefield(P1, &[BEARS])
        .hand(P0, &[BALL])
        .library(P0, &SIX)
        .library(P1, &SIX)
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.casts(BALL),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BALL),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(14),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    POD.titled("The Flame of Keld adds 2 to damage to each of several opponents")
        .interaction(&[BOLT, SHOCK, ADELINE, URZA, REKI])
        .at(1, P0, TurnStep::PostcombatMain)
        .permanents(
            P0,
            &[
                LAST_CHAPTER,
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P0, &[BOLT, SHOCK])
        .library(P0, &SIX)
        .library(P1, &SIX)
        .library(P2, &SIX)
        .actions(&[
            advance_to(4, TurnStep::PrecombatMain),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(Player(P2)),
            Resolve,
            Player(P2).life(35),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(36),
        ]),
];
