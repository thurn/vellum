// Generated from the card store by `just card header`: notes go below the end marker.
//! Ragnar {G}{W}{U}
//! Legendary Creature — Human Cleric, 2/2
//!
//! {G}{W}{U}, {T}: Regenerate target creature.
// End of the generated card header.
// Provisional (unread cbfee04c1649, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ragnar
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}{W}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&regenerate(target())),
    ])
    .card();
