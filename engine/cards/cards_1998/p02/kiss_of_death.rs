// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiss of Death {4}{B}{B}
//! Sorcery
//!
//! Kiss of Death deals 4 damage to target opponent or planeswalker. You gain 4 life.
// End of the generated card header.
// Provisional (unread b20c789bdb5a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KissOfDeath
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrOpponent,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[
            deal_damage_to_any_target(4),
            gain_life(you(), 4),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
