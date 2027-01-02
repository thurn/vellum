//! The color a player chooses for their commander before the game begins ([CR 903.4b]):
//! [`vellum_card::Ability::choose_commander_color`]. The commander is that color in every zone and
//! its owner's color identity has it, and a copy of the commander, for which nobody chose, is
//! colorless ([CR 607.2p]).
//!
//! [CR 607.2p]: https://yawgatog.com/resources/magic-rules/#R6072p
//! [CR 903.4b]: https://yawgatog.com/resources/magic-rules/#R9034b

use vellum_card::{Colors, TurnStep};
use vellum_engine::Zone;
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{GameFormat, ME, Resolve, THEM, advance_to};

use super::opponent_rules::castable;
use crate::names;

const CLARA: &str = names::CLARA_OSWALD;
const DOCTOR: &str = names::THE_SIXTH_DOCTOR;
const DOUBLE: &str = names::SPARK_DOUBLE;
const DUST: &str = names::ALL_IS_DUST;
const BLAST: &str = names::BLUE_ELEMENTAL_BLAST;
const IONA: &str = names::IONA_SHIELD_OF_EMERIA;
const SIGNET: &str = names::ARCANE_SIGNET;
const BOLT: &str = names::LIGHTNING_BOLT;
/// A creature for {U}{R}.
const MAGE: &str = names::GOBLIN_ELECTROMANCER;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
/// The commander of each other player.
const RAGAVAN: &str = names::RAGAVAN_NIMBLE_PILFERER;

/// P0 chose red for Clara Oswald, who starts in the command zone.
const RED_CLARA: Scenario = Scenario::new("red Clara")
    .format(GameFormat::Commander)
    .at(1, P0, TurnStep::PrecombatMain)
    .command_zone(P0, &[CLARA])
    .command_zone(P1, &[RAGAVAN])
    .commander_color(P0, Colors::RED);

const CHOSEN: &[Scenario] = &[
    RED_CLARA
        .titled(
            "a commander's chosen color makes it a red spell that Blue Elemental Blast counters",
        )
        .interaction(&[RAGAVAN, BLAST])
        .battlefield(P0, &[ISLAND; 6])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[BLAST])
        .actions(&[
            ME.casts(CLARA),
            THEM.casts(BLAST),
            // Countered, she would go to the graveyard, so her owner is asked.
            ME.yes(),
            ME.has(Zone::Command, CLARA, 1),
        ]),
    // She starts on the battlefield because Forge forgets the color when she is cast.
    RED_CLARA
        .titled("a copy of a commander doesn't have its chosen color")
        .interaction(&[RAGAVAN, DOUBLE, DUST])
        .command_zone(P0, &[])
        .commander(P0, CLARA)
        .permanents(P0, &[Permanent::new(CLARA)])
        .battlefield(P0, &[ISLAND; 11])
        .hand(P0, &[DOUBLE, DUST])
        .actions(&[
            ME.casts(DOUBLE),
            Resolve,
            ME.picks_up_to(CLARA),
            ME.controls(CLARA, 2),
            ME.casts(DUST),
            Resolve,
            ME.yes(),
            // Only the red one is sacrificed, and goes back to the command zone.
            ME.controls(CLARA, 1),
            ME.has(Zone::Command, CLARA, 1),
        ]),
    RED_CLARA
        .titled("a commander's chosen color is in its owner's color identity")
        .interaction(&[RAGAVAN, SIGNET, BOLT])
        .battlefield(P0, &[SIGNET])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(37),
        ]),
    // The red mana is of Clara Oswald's color and the blue mana of the Doctor's.
    RED_CLARA
        .titled("a chosen color joins the other commander's in their owner's color identity")
        .interaction(&[RAGAVAN, DOCTOR, SIGNET, MAGE])
        .seats(3)
        .command_zone(P0, &[CLARA, DOCTOR])
        .command_zone(P2, &[RAGAVAN])
        .battlefield(P0, &[SIGNET, SIGNET])
        .hand(P0, &[MAGE])
        .actions(&[ME.casts(MAGE), Resolve, ME.controls(MAGE, 1)]),
    RED_CLARA
        .titled("a ban on a commander's chosen color stops casting her from the command zone")
        .interaction(&[RAGAVAN, IONA])
        .battlefield(P0, &[ISLAND; 6])
        .battlefield(P1, &[PLAINS; 9])
        .hand(P1, &[IONA])
        .library(P0, &[ISLAND; 2])
        .library(P1, &[PLAINS; 2])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(IONA),
            Resolve,
            THEM.chooses_color(Colors::RED),
            advance_to(3, TurnStep::PrecombatMain),
            castable(ME, Zone::Command, CLARA, false),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(CLARA, CHOSEN)];
