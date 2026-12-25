// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiss of the Amesha {4}{W}{U}
//! Sorcery
//!
//! Target player gains 7 life and draws two cards.
// End of the generated card header.
// Provisional (unread 3742c5b6e145, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KissOfTheAmesha
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::And])
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            gain_life(target_player(), 7),
            draw(target_player(), 2),
        ]))])
    .card();
