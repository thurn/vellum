// Generated from the card store by `just card header`: notes go below the end marker.
//! Noble Vestige {2}{W}
//! Creature — Spirit, 1/2
//!
//! Flying
//! {T}: Prevent the next 1 damage that would be dealt to target player or planeswalker this turn.
// End of the generated card header.
// Provisional (unread c0b8aa1591c4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::NobleVestige
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 1))])
    .card();
