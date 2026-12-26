// Generated from the card store by `just card header`: notes go below the end marker.
//! Supreme Will {2}{U}
//! Instant
//!
//! Choose one —
//! • Counter target spell unless its controller pays {3}.
//! • Look at the top four cards of your library. Put one of them into your hand and the rest on the
//! bottom of your library in any order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SupremeWill
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &unless_its_controller_pays(&counter(target()), mana("{3}")),
            &[TargetSpec::spell()],
        ),
        Mode::new(&dig(you(), 4, taken_into_hand(1), LibraryOrder::Any), &[]),
    ]))])
    .card();
