// Generated from the card store by `just card header`: notes go below the end marker.
//! Implement of Examination {3}
//! Artifact
//!
//! {U}, Sacrifice this artifact: Draw a card.
//! When this artifact is put into a graveyard from the battlefield, draw a card.
// End of the generated card header.
// Provisional (unread a46e72435b10, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImplementOfExamination
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
        Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1)),
    ])
    .card();
