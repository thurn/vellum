// Generated from the card store by `just card header`: notes go below the end marker.
//! Castle Vantress
//! Land
//!
//! This land enters tapped unless you control an Island.
//! {T}: Add {U}.
//! {2}{U}{U}, {T}: Scry 2.
// End of the generated card header.
// Provisional (unread 25f2e3e10d7c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CastleVantress
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::Subtype(Subtype::Island),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::activated(Cost::of(mana("{2}{U}{U}"), &[CostPart::TAP])).effect(&scry(you(), 2)),
    ])
    .card();
