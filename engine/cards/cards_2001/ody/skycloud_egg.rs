// Generated from the card store by `just card header`: notes go below the end marker.
//! Skycloud Egg {1}
//! Artifact
//!
//! {2}, {T}, Sacrifice this artifact: Add {W}{U}. Draw a card. (Activate only as an instant.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkycloudEgg
    .abilities(&[Ability::mana_of_then(
        Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]),
        &[Term::one(ManaColor::White), Term::one(ManaColor::Blue)],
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
            Scenario::new("Skycloud Egg adds both its colors and draws a card")
                .battlefield(P0, &[Card::SkycloudEgg, Card::Island, Card::Island])
                .actions(&[
                    ME.activates(Card::SkycloudEgg, 0),
                    ME.mana(ManaColor::White, 1),
                    ME.mana(ManaColor::Blue, 1),
                    ME.has(Zone::Graveyard, Card::SkycloudEgg, 1),
                    ME.has(Zone::Hand, Card::Island, 1),
                ]),
        ];
}
