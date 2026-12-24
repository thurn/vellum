// Generated from the card store by `just card header`: notes go below the end marker.
//! Esper Charm {W}{U}{B}
//! Instant
//!
//! Choose one —
//! • Destroy target enchantment.
//! • Draw two cards.
//! • Target player discards two cards.
// End of the generated card header.
// Provisional (unread f33078b28549, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EsperCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            )],
        ),
        Mode::new(&draw(you(), 2), &[]),
        Mode::new(&discard(target_player(), 2), &[TargetSpec::player()]),
    ]))])
    .card();
