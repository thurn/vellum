// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadowblood Egg {1}
//! Artifact
//!
//! {2}, {T}, Sacrifice this artifact: Add {B}{R}. Draw a card. (Activate only as an instant.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowbloodEgg
    .abilities(&[Ability::mana_of_then(
        Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]),
        &[Term::one(ManaColor::Black), Term::one(ManaColor::Red)],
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
            Scenario::new("Shadowblood Egg adds both its colors and draws a card")
                .battlefield(P0, &[Card::ShadowbloodEgg, Card::Island, Card::Island])
                .actions(&[
                    ME.activates(Card::ShadowbloodEgg, 0),
                    ME.mana(ManaColor::Black, 1),
                    ME.mana(ManaColor::Red, 1),
                    ME.has(Zone::Graveyard, Card::ShadowbloodEgg, 1),
                    ME.has(Zone::Hand, Card::Island, 1),
                ]),
        ];
}
