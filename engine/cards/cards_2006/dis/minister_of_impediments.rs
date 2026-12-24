// Generated from the card store by `just card header`: notes go below the end marker.
//! Minister of Impediments {2}{W/U}
//! Creature — Human Advisor, 1/1
//!
//! ({W/U} can be paid with either {W} or {U}.)
//! {T}: Tap target creature.
// End of the generated card header.
// Provisional (unread 338af9fbf542, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinisterOfImpediments
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&Effect::Tap(target()))])
    .card();
