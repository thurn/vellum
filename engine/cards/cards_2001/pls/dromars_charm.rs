// Generated from the card store by `just card header`: notes go below the end marker.
//! Dromar's Charm {W}{U}{B}
//! Instant
//!
//! Choose one —
//! • You gain 5 life.
//! • Counter target spell.
//! • Target creature gets -2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread 88e99be79ddd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DromarsCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&gain_life(you(), 5), &[]),
        Mode::new(&counter(target()), &[TargetSpec::spell()]),
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
    ]))])
    .card();
