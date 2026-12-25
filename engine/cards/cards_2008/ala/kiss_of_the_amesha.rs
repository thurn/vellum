// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiss of the Amesha {4}{W}{U}
//! Sorcery
//!
//! Target player gains 7 life and draws two cards.
// End of the generated card header.
// Provisional (unread 8012b4bedad1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KissOfTheAmesha
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            gain_life(target_player(), 7),
            draw(target_player(), 2),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
