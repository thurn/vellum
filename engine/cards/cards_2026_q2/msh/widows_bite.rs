// Generated from the card store by `just card header`: notes go below the end marker.
//! Widow's Bite {1}{B}
//! Instant
//!
//! Teamwork 3 (As an additional cost to cast this spell, you may tap any number of creatures you
//! control with total power 3 or more.)
//! Choose one. If this spell was cast using teamwork, choose both instead.
//! • Target creature gains deathtouch until end of turn.
//! • Target creature gets -2/-2 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WidowsBite
    .abilities(&[Ability::modal(&Modal::both_if_teamwork(&[
        Mode::new(
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
    ]))])
    .casting(&[CastingOption::Teamwork(3)])
    .card();
