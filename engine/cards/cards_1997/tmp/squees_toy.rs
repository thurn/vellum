// Generated from the card store by `just card header`: notes go below the end marker.
//! Squee's Toy {1}
//! Artifact
//!
//! {T}: Prevent the next 1 damage that would be dealt to target creature this turn.
// End of the generated card header.
// Provisional (unread 21ec518ac398, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SqueesToy
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&prevent_next_damage(Recipients::Permanents(target()), 1))])
    .card();
