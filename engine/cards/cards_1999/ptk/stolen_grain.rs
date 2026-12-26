// Generated from the card store by `just card header`: notes go below the end marker.
//! Stolen Grain {4}{B}{B}
//! Sorcery
//!
//! Stolen Grain deals 5 damage to target opponent or planeswalker. You gain 5 life.
// End of the generated card header.
// Provisional (unread 8d4b7daea8e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StolenGrain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrOpponent,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[
            deal_damage_to_any_target(5),
            gain_life(you(), 5),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
