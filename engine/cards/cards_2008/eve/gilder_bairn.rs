// Generated from the card store by `just card header`: notes go below the end marker.
//! Gilder Bairn {1}{G/U}{G/U}
//! Creature — Ouphe, 1/3
//!
//! {2}{G/U}, {Q}: Double the number of each kind of counter on target permanent. ({Q} is the untap
//! symbol.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GilderBairn
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{G/U}"), &[CostPart::UNTAP]))
            .target(&TargetSpec::permanent(Filter::Any))
            .effect(&double_each_kind_of_counter(target())),
    ])
    .card();
