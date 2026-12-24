// Generated from the card store by `just card header`: notes go below the end marker.
//! Hardened Tactician {1}{W}{B}
//! Creature — Human Warrior, 2/4
//!
//! {1}, Sacrifice a token: Draw a card.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HardenedTactician
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::sacrifice(Filter::Token)]))
            .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TACTICIAN: &str = Card::HardenedTactician;
    // Dragonback Lancer's mobilize makes the Warrior token.
    const WARRIOR: Permanent = Permanent::token("Warrior Token");

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Hardened Tactician sacrifices a token to draw a card")
                .interaction(&[Card::DragonbackLancer])
                .battlefield(P0, &[TACTICIAN, Card::DragonbackLancer, Card::Island])
                .permanents(P0, &[WARRIOR])
                .library(P0, &[Card::Swamp])
                .actions(&[
                    ME.activates(TACTICIAN, 0),
                    ME.controls("Warrior Token", 0),
                    Resolve,
                    ME.has(Zone::Hand, Card::Swamp, 1),
                ]),
        ];
}
