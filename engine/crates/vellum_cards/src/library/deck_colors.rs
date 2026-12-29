//! Colors marked on a card as its player built their deck
//! ([CR 207.5](https://yawgatog.com/resources/magic-rules/#R2075)): what a copy of the card has,
//! and what a permanent has that gained only its mana ability.

use vellum_card::{Castings, FaceIx};
use vellum_engine::TurnStep;
use vellum_engine::Zone;
use vellum_scenario::{Action, P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const SPIRES: &str = names::CRYPTIC_SPIRES;
const BLACK_GREEN: &str = "Cryptic Spires [BG]";
const STAGE: &str = names::THESPIANS_STAGE;
const SAFEHOUSE: &str = names::MIRRAN_SAFEHOUSE;
const WATCHWOLF: &str = props::GREEN_WHITE_CREATURE.card;

const COPIED: &[Scenario] = &[
    // The marks are rules text, which a copy has (CR 707.2).
    Scenario::new("A copy makes the colors circled on the land it copied")
        .interaction(&[STAGE])
        .battlefield(P0, &[STAGE, names::PLAINS, names::PLAINS])
        .battlefield(P1, &[BLACK_GREEN])
        .hand(P0, &[WATCHWOLF])
        .actions(&[
            ME.activates(STAGE, 1),
            ME.targets(SPIRES),
            Resolve,
            ME.controls(SPIRES, 1),
            ME.tapped(SPIRES, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(WATCHWOLF),
            ME.tapped(SPIRES, 1),
            THEM.tapped(SPIRES, 0),
            Resolve,
            ME.controls(WATCHWOLF, 1),
        ]),
    Scenario::new("In a game of three a copy of the third player's land makes its colors")
        .seats(3)
        .interaction(&[STAGE])
        .battlefield(P0, &[STAGE, names::PLAINS, names::PLAINS])
        .battlefield(P2, &[BLACK_GREEN])
        .hand(P0, &[WATCHWOLF])
        .actions(&[
            ME.activates(STAGE, 1),
            ME.targets(SPIRES),
            Resolve,
            ME.controls(SPIRES, 1),
            Player(P2).controls(SPIRES, 1),
            advance_to(4, TurnStep::PrecombatMain),
            ME.casts(WATCHWOLF),
            Resolve,
            ME.controls(WATCHWOLF, 1),
        ]),
];

const MERGED: &[Scenario] = &[
    // Glasspool Mimic becomes Gemrazer with every ability of the card under it, whose circled
    // colors are part of its text (CR 731.2a, CR 707.2). Only the merged land and the copy make
    // black mana, so {B}{B} takes both.
    Scenario::new("A copy of a merged creature makes the colors circled on the land under it")
        .interaction(&[
            names::NATURES_REVOLT,
            names::GEMRAZER,
            names::GLASSPOOL_MIMIC,
            names::BLACK_KNIGHT,
        ])
        .battlefield(
            P0,
            &[
                names::NATURES_REVOLT,
                BLACK_GREEN,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(
            P0,
            &[names::GEMRAZER, names::GLASSPOOL_MIMIC, names::BLACK_KNIGHT],
        )
        .actions(&[
            Action::Cast {
                player: P0,
                card: names::GEMRAZER,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.targets(SPIRES),
            Resolve,
            ME.yes(),
            ME.controls(names::GEMRAZER, 1),
            ME.casts(names::GLASSPOOL_MIMIC),
            Resolve,
            ME.picks_up_to(names::GEMRAZER),
            ME.controls(names::GEMRAZER, 2),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(names::BLACK_KNIGHT),
            ME.tapped(names::GEMRAZER, 2),
            Resolve,
            ME.controls(names::BLACK_KNIGHT, 1),
        ]),
];

const GRANTED: &[Scenario] = &[
    // The ability is linked to the marks of its own card: "If a permanent somehow gains that mana
    // ability without becoming a copy of Cryptic Spires, the ability it gained won't produce any
    // mana as it resolves."
    Scenario::new("A permanent given only the mana ability makes no mana")
        .interaction(&[SAFEHOUSE])
        .battlefield(P0, &[SAFEHOUSE, names::PLAINS])
        .graveyard(P0, &[BLACK_GREEN])
        .hand(P0, &[WATCHWOLF, props::COLORLESS_CREATURE.card])
        .actions(&[
            ME.has(Zone::Graveyard, SPIRES, 1),
            // The free Ornithopter can be cast, and the Watchwolf can't.
            ME.deciding(vellum_engine::DecisionKind::Priority, 2),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(SPIRES, COPIED), (SPIRES, MERGED), (SPIRES, GRANTED)];
