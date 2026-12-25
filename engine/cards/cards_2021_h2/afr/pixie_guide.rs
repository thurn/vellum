// Generated from the card store by `just card header`: notes go below the end marker.
//! Pixie Guide {1}{U}
//! Creature — Faerie, 1/3
//!
//! Flying
//! Grant an Advantage — If you would roll one or more dice, instead roll that many dice plus one
//! and ignore the lowest roll.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PixieGuide
    .keywords(Keywords::FLYING)
    .flavor_words(&[FlavorWord::new(0, "Grant an Advantage")])
    .abilities(&[Ability::replacing(&Replacement::roll_die_advantage(
        Players::You,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ROLLER: &str = Card::ArcaneInvestigator;

    pub const SCENARIOS: &[Scenario] = &[
        // Two Pixie Guides roll three dice and keep only the highest.
        Scenario::new("Two Pixie Guides ignore the two lowest of three dice")
            .interaction(&[ROLLER])
            .rolls(&[3, 8, 12])
            .battlefield(P0, &[Card::PixieGuide, Card::PixieGuide, ROLLER])
            .permanents(P0, &[Permanent::new(Card::Island); 6])
            .library(P0, &[Card::Plains, Card::Swamp, Card::Forest, Card::Island])
            .actions(&[
                ME.activates(ROLLER, 0),
                Resolve,
                ME.picks(Card::Swamp),
                ME.picks(Card::Plains),
                ME.has(Zone::Hand, Card::Swamp, 1),
            ]),
    ];
}
