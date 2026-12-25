// Generated from the card store by `just card header`: notes go below the end marker.
//! Shredder's Revenge {2}{B}
//! Sorcery
//!
//! Choose one —
//! • Target player discards two cards.
//! • Target player draws two cards and loses 2 life.
// End of the generated card header.
// Provisional (unread e60f9ce76445, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShreddersRevenge
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&discard(target_player(), 2), &[TargetSpec::player()]),
        Mode::new(
            &sequence(&[draw(target_player(), 2), lose_life(target_player(), 2)]),
            &[TargetSpec::player()],
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
