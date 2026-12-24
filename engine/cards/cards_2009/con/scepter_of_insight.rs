// Generated from the card store by `just card header`: notes go below the end marker.
//! Scepter of Insight {1}{U}{U}
//! Artifact
//!
//! {3}{U}, {T}: Draw a card.
// End of the generated card header.
// Provisional (unread 67bd3c16372e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScepterOfInsight
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{U}"), &[CostPart::TAP])).effect(&draw(you(), 1)),
    ])
    .card();
