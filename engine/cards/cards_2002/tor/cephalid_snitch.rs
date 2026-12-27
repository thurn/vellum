// Generated from the card store by `just card header`: notes go below the end marker.
//! Cephalid Snitch {1}{U}
//! Creature — Octopus Wizard, 1/1
//!
//! Sacrifice this creature: Target creature loses protection from black until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CephalidSnitch
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::lose_protection_from(Colors::BLACK)],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // White Knight has protection from black.
        Scenario::new("a creature that lost protection from black is a target of a black spell")
            .interaction(&[Card::WhiteKnight, Card::DoomBlade])
            .battlefield(P0, &[Card::CephalidSnitch, Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::DoomBlade])
            .battlefield(P1, &[Card::WhiteKnight])
            .actions(&[
                ME.activates(Card::CephalidSnitch, 0),
                ME.targets(Card::WhiteKnight),
                Resolve,
                ME.casts(Card::DoomBlade),
                Resolve,
                THEM.has(Zone::Graveyard, Card::WhiteKnight, 1),
            ]),
    ];
}
