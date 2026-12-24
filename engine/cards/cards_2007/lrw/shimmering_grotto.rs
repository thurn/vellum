// Generated from the card store by `just card header`: notes go below the end marker.
//! Shimmering Grotto
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 689685253580, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShimmeringGrotto
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
