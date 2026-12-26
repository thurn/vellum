// Generated from the card store by `just card header`: notes go below the end marker.
//! Standing Stones {3}
//! Artifact
//!
//! {1}, {T}, Pay 1 life: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 2d93fa63906b, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StandingStones
    .abilities(&[Ability::mana(
        Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::Life(1)]),
        ManaSet::any_color(1),
    )])
    .card();
