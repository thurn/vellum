// Generated from the card store by `just card header`: notes go below the end marker.
//! Mossfire Egg {1}
//! Artifact
//!
//! {2}, {T}, Sacrifice this artifact: Add {R}{G}. Draw a card. (Activate only as an instant.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MossfireEgg
    .abilities(&[Ability::mana_of_then(
        Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]),
        &[Term::one(ManaColor::Red), Term::one(ManaColor::Green)],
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
            Scenario::new("Mossfire Egg adds both its colors and draws a card")
                .battlefield(P0, &[Card::MossfireEgg, Card::Island, Card::Island])
                .actions(&[
                    ME.activates(Card::MossfireEgg, 0),
                    ME.mana(ManaColor::Red, 1),
                    ME.mana(ManaColor::Green, 1),
                    ME.has(Zone::Graveyard, Card::MossfireEgg, 1),
                    ME.has(Zone::Hand, Card::Island, 1),
                ]),
        ];
}
