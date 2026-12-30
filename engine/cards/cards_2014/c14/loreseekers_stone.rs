// Generated from the card store by `just card header`: notes go below the end marker.
//! Loreseeker's Stone {6}
//! Artifact
//!
//! {3}, {T}: Draw three cards. This ability costs {1} more to activate for each card in your hand.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoreseekersStone
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}"),
        &[
            CostPart::GenericMana(&Amount::Count(&hand_of(&Players::You))),
            CostPart::TAP,
        ],
    ))
    .effect(&draw(you(), 3))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STONE: &str = Card::LoreseekersStone;

    pub const SCENARIOS: &[Scenario] = &[
        // Two cards in hand make the ability cost {5}, every land here.
        Scenario::new("The Stone costs {1} more for each card in hand and draws three")
            .interaction(&[])
            .battlefield(
                P0,
                &[
                    STONE,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[Card::Mountain, Card::Mountain])
            .library(P0, &[Card::Swamp; 8])
            .library(P1, &[Card::Swamp; 8])
            .actions(&[
                ME.activates(STONE, 0),
                Resolve,
                ME.has(Zone::Hand, Card::Swamp, 3),
            ]),
    ];
}
