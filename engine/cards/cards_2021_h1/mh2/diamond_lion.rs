// Generated from the card store by `just card header`: notes go below the end marker.
//! Diamond Lion {2}
//! Artifact Creature — Cat, 2/2
//!
//! {T}, Discard your hand, Sacrifice this creature: Add three mana of any one color. Activate only
//! as an instant.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiamondLion
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::TAP, CostPart::DiscardHand, CostPart::SACRIFICE]),
        ManaSet::any_color(3),
    )
    .as_an_instant()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LION: &str = Card::DiamondLion;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Diamond Lion discards the hand for three mana of one color")
                .battlefield(P0, &[LION, LION])
                .hand(P0, &[Card::Island, Card::Plains])
                .actions(&[
                    ME.activates(LION, 0),
                    ME.chooses_color(Colors::BLUE),
                    stack(0),
                    ME.mana(ManaColor::Blue, 3),
                    ME.has_cards(Zone::Hand, 0),
                    ME.has(Zone::Graveyard, LION, 1),
                    ME.controls(LION, 1),
                ]),
        ];
}
