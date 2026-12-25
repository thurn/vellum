// Generated from the card store by `just card header`: notes go below the end marker.
//! Go Blank {2}{B}
//! Sorcery
//!
//! Target player discards two cards. Then exile that player's graveyard.
// End of the generated card header.
// Provisional (unread a61d24d4e4fb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoBlank
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::StopThen])
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            discard(target_player(), 2),
            exile(graveyard_of(&target_player())),
        ]))])
    .card();
