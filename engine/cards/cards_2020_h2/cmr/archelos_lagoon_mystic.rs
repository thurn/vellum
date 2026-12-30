// Generated from the card store by `just card header`: notes go below the end marker.
//! Archelos, Lagoon Mystic {1}{B}{G}{U}
//! Legendary Creature — Turtle Shaman, 2/4
//!
//! As long as Archelos is tapped, other permanents enter tapped.
//! As long as Archelos is untapped, other permanents enter untapped.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchelosLagoonMystic
    .abilities(&[
        Ability::replacing(&Replacement::enter_tapped(&Filter::Any))
            .only_if(&Condition::Is(this(), Filter::Tapped)),
        Ability::replacing(&Replacement::enter_untapped(&Filter::Any))
            .only_if(&Condition::Is(this(), untapped())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARCHELOS: &str = Card::ArchelosLagoonMystic;
    const TOWER: &str = Card::CoastalTower;
    const GROWTH: &str = Card::RampantGrowth;
    const TAPPED: &[Permanent] = &[Permanent::new(ARCHELOS).tapped()];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a tapped Archelos has each player's permanents enter tapped")
            .permanents(P0, TAPPED)
            .hand(P0, &[Card::Forest])
            .hand(P1, &[Card::Swamp])
            .actions(&[
                ME.plays(Card::Forest),
                ME.tapped(Card::Forest, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.plays(Card::Swamp),
                THEM.tapped(Card::Swamp, 1),
            ]),
        Scenario::new("an untapped Archelos has a land that enters tapped enter untapped")
            .interaction(&[TOWER])
            .battlefield(P0, &[ARCHELOS])
            .hand(P0, &[TOWER])
            .actions(&[ME.plays(TOWER), ME.tapped(TOWER, 0)]),
        Scenario::new("an untapped Archelos untaps a land that a spell puts there tapped")
            .interaction(&[GROWTH])
            .battlefield(P0, &[ARCHELOS, Card::Forest, Card::Forest])
            .hand(P0, &[GROWTH])
            .library(P0, &[Card::Swamp])
            .actions(&[
                ME.casts(GROWTH),
                Resolve,
                ME.picks_up_to(Card::Swamp),
                ME.controls(Card::Swamp, 1),
                ME.tapped(Card::Swamp, 0),
            ]),
        Scenario::new("Archelos itself enters untapped")
            .battlefield(P0, &[Card::Island, Card::Forest, Card::Swamp, Card::Swamp])
            .hand(P0, &[ARCHELOS])
            .actions(&[ME.casts(ARCHELOS), Resolve, ME.tapped(ARCHELOS, 0)]),
    ];
}
