// Generated from the card store by `just card header`: notes go below the end marker.
//! Claws of Gix {0}
//! Artifact
//!
//! {1}, Sacrifice a permanent: You gain 1 life.
// End of the generated card header.
// Provisional (unread 4f3fb96f809d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClawsOfGix
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::sacrifice(Filter::Any)]))
            .effect(&gain_life(you(), 1)),
    ])
    .card();
