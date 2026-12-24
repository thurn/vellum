// Generated from the card store by `just card header`: notes go below the end marker.
//! Duskmantle, House of Shadow
//! Land
//!
//! {T}: Add {C}.
//! {U}{B}, {T}: Target player mills a card.
// End of the generated card header.
// Provisional (unread f41a8ed669d4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuskmantleHouseOfShadow
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{U}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 1)),
    ])
    .card();
