// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampiric Touch {2}{B}
//! Sorcery
//!
//! Vampiric Touch deals 2 damage to target opponent or planeswalker and you gain 2 life.
// End of the generated card header.
// Provisional (unread 27d1d3d60099, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VampiricTouch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrOpponent,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&sequence(&[
            deal_damage_to_any_target(2),
            gain_life(you(), 2),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
