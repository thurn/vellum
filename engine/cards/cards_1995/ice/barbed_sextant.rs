// Generated from the card store by `just card header`: notes go below the end marker.
//! Barbed Sextant {1}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Add one mana of any color. Draw a card at the beginning of
//! the next turn's upkeep.
// End of the generated card header.
// Provisional (unread 87aad7936165, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarbedSextant
    .abilities(&[
        Ability::mana_then(
            Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]),
            &sequence(&[add_mana(you(), ManaSet::any_color(1)), delay(1)]),
        ),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The Sextant pays for a white spell and draws at the next upkeep")
                .battlefield(P0, &[Card::BarbedSextant, Card::Island])
                .hand(P0, &[Prop::Artifact])
                .library(P0, &[Card::Plains, Card::Forest])
                .library(P1, &[Card::Swamp, Card::Mountain])
                .actions(&[
                    ME.casts(Prop::Artifact),
                    ME.has(Zone::Graveyard, Card::BarbedSextant, 1),
                    Resolve,
                    ME.controls(Prop::Artifact, 1),
                    advance_to(2, TurnStep::Draw),
                    ME.has(Zone::Hand, Card::Plains, 1),
                ]),
        ];
}
