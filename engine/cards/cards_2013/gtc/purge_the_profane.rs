// Generated from the card store by `just card header`: notes go below the end marker.
//! Purge the Profane {2}{W}{B}
//! Sorcery
//!
//! Target opponent discards two cards and you gain 2 life.
// End of the generated card header.
// Provisional (unread 76715ff6ff8f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PurgeTheProfane
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            discard(target_player(), 2),
            gain_life(you(), 2),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
