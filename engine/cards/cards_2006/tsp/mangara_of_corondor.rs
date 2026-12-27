// Generated from the card store by `just card header`: notes go below the end marker.
//! Mangara of Corondor {1}{W}{W}
//! Legendary Creature — Human Wizard, 1/1
//!
//! {T}: Exile Mangara and target permanent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MangaraOfCorondor
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&exile(Objects::And(&this(), &target())))])
    .wordings(&[Wording::of(0).short_name().refers(&[(0, Reference::Name)])])
    .card();
