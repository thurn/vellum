// Generated from the card store by `just card header`: notes go below the end marker.
//! Read the Tides {5}{U}
//! Sorcery
//!
//! Choose one —
//! • Draw three cards.
//! • Return up to two target creatures to their owners' hands.
// End of the generated card header.
// Provisional (unread 602e2d792d87, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReadTheTides
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&draw(you(), 3), &[]),
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            )],
        ),
    ]))])
    .card();
