// Generated from the card store by `just card header`: notes go below the end marker.
//! Hope Charm {W}
//! Instant
//!
//! Choose one —
//! • Target creature gains first strike until end of turn.
//! • Target player gains 2 life.
//! • Destroy target Aura.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HopeCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(&gain_life(target_player(), 2), &[TargetSpec::player()]),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::Subtype(Subtype::Aura))],
        ),
    ]))])
    .card();
