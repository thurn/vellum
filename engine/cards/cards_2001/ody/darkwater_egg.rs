// Generated from the card store by `just card header`: notes go below the end marker.
//! Darkwater Egg {1}
//! Artifact
//!
//! {2}, {T}, Sacrifice this artifact: Add {U}{B}. Draw a card. (Activate only as an instant.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkwaterEgg
    .abilities(&[Ability::mana_of_then(
        Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]),
        &[Term::one(ManaColor::Blue), Term::one(ManaColor::Black)],
        &sequence(&[
            Effect::Mana(ManaGain::Product { player: you() }),
            draw(you(), 1),
        ]),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Darkwater Egg adds both its colors and draws a card")
                .battlefield(P0, &[Card::DarkwaterEgg, Card::Island, Card::Island])
                .actions(&[
                    ME.activates(Card::DarkwaterEgg, 0),
                    ME.mana(ManaColor::Blue, 1),
                    ME.mana(ManaColor::Black, 1),
                    ME.has(Zone::Graveyard, Card::DarkwaterEgg, 1),
                    ME.has(Zone::Hand, Card::Island, 1),
                ]),
        ];
}
