// Generated from the card store by `just card header`: notes go below the end marker.
//! Implement of Improvement {1}
//! Artifact
//!
//! {W}, Sacrifice this artifact: You gain 2 life.
//! When this artifact is put into a graveyard from the battlefield, draw a card.
// End of the generated card header.
// Provisional (unread e47e134ecfbb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImplementOfImprovement
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 2)),
        Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1)),
    ])
    .card();
