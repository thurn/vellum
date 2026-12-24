// Generated from the card store by `just card header`: notes go below the end marker.
//! Thresher Lizard {2}{R}
//! Creature — Lizard, 3/2
//!
//! This creature gets +1/+2 as long as you have one or fewer cards in hand.
// End of the generated card header.
// Provisional (unread 3070046ec225, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThresherLizard
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&hand_of(&Players::You)),
            Comparison::AtMost,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(1, 2)],
    })])
    .card();
