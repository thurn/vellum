// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Read {3}{U}
//! Instant
//!
//! Choose one —
//! • Counter target spell unless its controller pays {4}.
//! • Draw two cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulRead
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &unless_its_controller_pays(&counter(target()), mana("{4}")),
            &[TargetSpec::spell()],
        ),
        Mode::new(&draw(you(), 2), &[]),
    ]))])
    .card();
