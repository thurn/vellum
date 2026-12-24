// Generated from the card store by `just card header`: notes go below the end marker.
//! Niall Silvain {G}{G}{G}
//! Creature — Ouphe, 2/2
//!
//! {G}{G}{G}{G}, {T}: Regenerate target creature.
// End of the generated card header.
// Provisional (unread b2ab8ef66904, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NiallSilvain
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}{G}{G}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&regenerate(target())),
    ])
    .card();
