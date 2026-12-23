//! Scenarios for targets compared with each other, as each is chosen
//! ([CR 601.2c](https://yawgatog.com/resources/magic-rules/#R6012c)) and as the ability
//! resolves ([CR 608.2b](https://yawgatog.com/resources/magic-rules/#R6082b)). The cards say
//! "that share a creature type" and "with total mana value X or less". The second reads an X
//! chosen as an earlier ability resolves
//! ([CR 107.3f](https://yawgatog.com/resources/magic-rules/#R1073f)).

use vellum_card::{CounterKind, Zone};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Permanent, Resolve, THEM, advance_to};

use crate::{names, props};

const TUNNEL: &str = names::SECRET_TUNNEL;
const SOZIN: &str = names::THE_RISE_OF_SOZIN;
const FIRE_LORD: &str = "Fire Lord Sozin";
const ELVES: &str = names::LLANOWAR_ELVES;
const VISIONARY: &str = names::ELVISH_VISIONARY;
const COLOSSUS: &str = names::CHAMELEON_COLOSSUS;
const BEARS: &str = props::GREEN_CREATURE.card;
const WATCHWOLF: &str = props::GREEN_WHITE_CREATURE.card;
const ORNITHOPTER: &str = props::COLORLESS_CREATURE.card;
const BOUNCE: &str = props::REMOVAL.card;
const INTIMIDATOR: &str = names::BOLDWYR_INTIMIDATOR;
const EARTHBENDING: &str = names::EARTHBENDING_LESSON;
const MAGIC: &str = names::CONTROL_MAGIC;

/// "Two target creatures you control that share a creature type can't be blocked this turn."
const SHARING: &[Scenario] = &[
    // Grizzly Bears shares a type with neither Elf, so it is never offered, and once Llanowar
    // Elves is chosen the other Elf is the one creature left.
    Scenario::new("Two target creatures that share a creature type leave out one that doesn't")
        .interaction(&[ELVES, VISIONARY])
        .battlefield(
            P0,
            &[
                TUNNEL,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                ELVES,
                VISIONARY,
                BEARS,
            ],
        )
        .battlefield(P1, &[WATCHWOLF, BEARS])
        .actions(&[
            ME.activates(TUNNEL, 2),
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(ELVES),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ELVES),
            ME.attacks_with(VISIONARY),
            ME.done_attacking(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
            ME.controls(ELVES, 1),
            ME.controls(VISIONARY, 1),
        ]),
    // Chameleon Colossus has every creature type, so it goes with either of two creatures that
    // share none.
    Scenario::new("A changeling shares a creature type with every other target")
        .interaction(&[ELVES, COLOSSUS])
        .battlefield(
            P0,
            &[
                TUNNEL,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                ELVES,
                BEARS,
                COLOSSUS,
            ],
        )
        .battlefield(P1, &[WATCHWOLF])
        .actions(&[
            ME.activates(TUNNEL, 2),
            ME.deciding(DecisionKind::Target, 3),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(COLOSSUS),
            ME.done_attacking(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(14),
        ]),
    // The ruling on Secret Tunnel: the other "still can't be blocked this turn as long as it
    // has a creature type that the other card had as it left the battlefield."
    Scenario::new("A target that shared a type with one that left still can't be blocked")
        .interaction(&[ELVES, VISIONARY])
        .battlefield(
            P0,
            &[
                TUNNEL,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                ELVES,
                VISIONARY,
            ],
        )
        .battlefield(
            P1,
            &[WATCHWOLF, names::ISLAND, names::ISLAND, names::ISLAND],
        )
        .hand(P1, &[BOUNCE])
        .actions(&[
            ME.activates(TUNNEL, 2),
            ME.targets(ELVES),
            THEM.casts(BOUNCE),
            THEM.targets(ELVES),
            Resolve,
            ME.has(Zone::Hand, ELVES, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VISIONARY),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(19),
            ME.controls(VISIONARY, 1),
        ]),
    // Boldwyr Intimidator makes Llanowar Elves a Coward in response. The two targets no longer
    // share a type, so both are illegal and either can be blocked.
    Scenario::new("Two targets that no longer share a creature type are both illegal")
        .interaction(&[INTIMIDATOR, ELVES, VISIONARY])
        .battlefield(
            P0,
            &[
                TUNNEL,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                ELVES,
                VISIONARY,
            ],
        )
        .battlefield(P1, &[INTIMIDATOR, names::MOUNTAIN])
        .actions(&[
            ME.activates(TUNNEL, 2),
            ME.targets(ELVES),
            THEM.activates(INTIMIDATOR, 1),
            THEM.targets(ELVES),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VISIONARY),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, INTIMIDATOR),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(20),
            ME.has(Zone::Graveyard, VISIONARY, 1),
        ]),
    // Earthbend makes the land itself a creature with haste.
    Scenario::new("A land that can't be blocked attacks as a creature past a blocker")
        .interaction(&[EARTHBENDING])
        .battlefield(
            P0,
            &[
                TUNNEL,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .battlefield(P1, &[WATCHWOLF, BEARS])
        .hand(P0, &[EARTHBENDING])
        .actions(&[
            ME.casts(EARTHBENDING),
            ME.targets(TUNNEL),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TUNNEL),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(16),
        ]),
];

/// "You may pay {X}. When you do, put any number of target creature cards with total mana
/// value X or less from that player's graveyard onto the battlefield under your control."
const TOTAL: &[Scenario] = &[
    // X is 4: with the Ornithopter's 0 and one creature's 2, the Colossus's 4 no longer fits.
    Scenario::new("Targets with a total mana value of X or less stop at X")
        .interaction(&[COLOSSUS])
        .permanents(P0, &[Permanent::new(SOZIN).transformed()])
        .battlefield(P0, &[names::SWAMP])
        .graveyard(P1, &[ORNITHOPTER, BEARS, WATCHWOLF, COLOSSUS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FIRE_LORD),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            THEM.life(15),
            ME.yes(),
            ME.x(4),
            ME.target_count(3),
            ME.targets(ORNITHOPTER),
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(BEARS),
            Resolve,
            ME.controls(ORNITHOPTER, 1),
            ME.controls(BEARS, 1),
            ME.controls(WATCHWOLF, 1),
            THEM.has(Zone::Graveyard, COLOSSUS, 1),
        ]),
    Scenario::new("An X of 0 is paid, and takes a creature card with mana value 0")
        .permanents(P0, &[Permanent::new(SOZIN).transformed()])
        .graveyard(P1, &[ORNITHOPTER, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FIRE_LORD),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.yes(),
            ME.x(0),
            ME.target_count(1),
            Resolve,
            ME.controls(ORNITHOPTER, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("The Saga exiles the cards with the chosen name and no permanent")
        .at(2, P1, TurnStep::PostcombatMain)
        .permanents(P0, &[Permanent::new(SOZIN).counters(CounterKind::Lore, 1)])
        .battlefield(P1, &[BEARS])
        .graveyard(P1, &[BEARS])
        .hand(P1, &[BEARS, BEARS, WATCHWOLF])
        .library(P0, &[names::SWAMP, names::SWAMP])
        .library(P1, &[names::FOREST, names::FOREST, BEARS])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.names(BEARS),
            ME.picks_up_to(BEARS),
            ME.picks_up_to(BEARS),
            ME.picks_up_to(BEARS),
            ME.picks_up_to(BEARS),
            THEM.has(Zone::Exile, BEARS, 4),
            THEM.has(Zone::Hand, WATCHWOLF, 1),
            THEM.controls(BEARS, 1),
        ]),
    Scenario::new("The Saga may exile fewer than four cards with the chosen name")
        .at(1, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(SOZIN).counters(CounterKind::Lore, 1)])
        .hand(P1, &[BEARS, BEARS, BEARS, BEARS, BEARS])
        .library(P0, &[names::SWAMP, names::SWAMP])
        .library(P1, &[names::FOREST, names::FOREST])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.names(BEARS),
            ME.picks_up_to(BEARS),
            ME.picks_up_to(BEARS),
            ME.done_picking(),
            THEM.has(Zone::Exile, BEARS, 2),
            THEM.has(Zone::Hand, BEARS, 3),
        ]),
    Scenario::new("The Saga exiles nothing when the opponent has no card with the chosen name")
        .at(1, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(SOZIN).counters(CounterKind::Lore, 1)])
        .hand(P1, &[BEARS])
        .library(P0, &[names::SWAMP, names::SWAMP])
        .library(P1, &[names::FOREST, names::FOREST])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.names_another_card(),
            THEM.has_cards(Zone::Exile, 0),
            THEM.has(Zone::Hand, BEARS, 1),
        ]),
    Scenario::new("A stolen Saga returns transformed under the player who controlled it")
        .interaction(&[MAGIC, names::OPALESCENCE])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::OPALESCENCE,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[MAGIC])
        .permanents(P1, &[Permanent::new(SOZIN).counters(CounterKind::Lore, 2)])
        .library(P0, &[names::PLAINS, names::PLAINS])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(MAGIC),
            Resolve,
            ME.controls(SOZIN, 1),
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.controls(FIRE_LORD, 1),
            THEM.controls(FIRE_LORD, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(TUNNEL, SHARING), (SOZIN, TOTAL)];
