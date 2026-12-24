// Generated from the card store by `just card header`: notes go below the end marker.
//! Astrolabe {3}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Add two mana of any one color. Draw a card at the beginning
//! of the next turn's upkeep.
// End of the generated card header.
// Provisional (unread a768be08ae84, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Astrolabe
    .abilities(&[
        Ability::mana_then(
            Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]),
            &sequence(&[add_mana(you(), ManaSet::any_color(2)), delay(1)]),
        ),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
