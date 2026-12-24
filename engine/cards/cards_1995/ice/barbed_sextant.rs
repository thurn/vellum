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
