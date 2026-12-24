// Generated from the card store by `just card header`: notes go below the end marker.
//! Fyndhorn Brownie {2}{G}
//! Creature — Ouphe, 1/1
//!
//! {2}{G}, {T}: Untap target creature.
// End of the generated card header.
// Provisional (unread 3a3ddc489d8a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FyndhornBrownie
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Untap(target())),
    ])
    .card();
