// Generated from the card store by `just card header`: notes go below the end marker.
//! Mental Agony {3}{B}
//! Sorcery
//!
//! Target player discards two cards and loses 2 life.
// End of the generated card header.
// Provisional (unread 96faa0065bab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MentalAgony
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            discard(target_player(), 2),
            lose_life(target_player(), 2),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
