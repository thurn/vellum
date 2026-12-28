// Generated from the card store by `just card header`: notes go below the end marker.
//! Confusticate and Bebother {2}{U}
//! Instant
//!
//! Choose one —
//! • Counter target spell unless its controller pays {4}.
//! • Draw two cards, then discard a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConfusticateAndBebother
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &unless_its_controller_pays(&counter(target()), mana("{4}")),
            &[TargetSpec::spell()],
        ),
        Mode::new(&sequence(&[draw(you(), 2), discard(you(), 1)]), &[]),
    ]))])
    .card();
