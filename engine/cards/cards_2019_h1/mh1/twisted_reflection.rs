// Generated from the card store by `just card header`: notes go below the end marker.
//! Twisted Reflection {1}{U}
//! Instant
//!
//! Choose one —
//! • Target creature gets -6/-0 until end of turn.
//! • Switch target creature's power and toughness until end of turn.
//! Entwine {B} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwistedReflection
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(-6, 0)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &modify(target(), &[Modification::SwitchPt], Duration::EndOfTurn),
            &[TargetSpec::creature()],
        ),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{B}"),
        parts: &[],
    }])
    .card();
