// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirrodin's Core
//! Land
//!
//! {T}: Add {C}.
//! {T}: Put a charge counter on this land.
//! {T}, Remove a charge counter from this land: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 5620dce93a63, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrodinsCore
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::TAP).effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::remove(CounterKind::Charge)]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
