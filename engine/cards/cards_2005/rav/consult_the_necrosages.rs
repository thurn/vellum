// Generated from the card store by `just card header`: notes go below the end marker.
//! Consult the Necrosages {1}{U}{B}
//! Sorcery
//!
//! Choose one —
//! • Target player draws two cards.
//! • Target player discards two cards.
// End of the generated card header.
// Provisional (unread 0effa52d4c42, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConsultTheNecrosages
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&draw(target_player(), 2), &[TargetSpec::player()]),
        Mode::new(&discard(target_player(), 2), &[TargetSpec::player()]),
    ]))])
    .card();
