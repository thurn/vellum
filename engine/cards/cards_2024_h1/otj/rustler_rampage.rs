// Generated from the card store by `just card header`: notes go below the end marker.
//! Rustler Rampage {W}
//! Instant
//!
//! Spree (Choose one or more additional costs.)
//! + {1} — Untap all creatures target player controls.
//! + {1} — Target creature gains double strike until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RustlerRampage
    .abilities(&[Ability::modal(&Modal::spree(&[
        Mode::new(
            &Effect::Untap(permanents_controlled_by(&target_player(), creature())),
            &[TargetSpec::player()],
        )
        .costed(mana("{1}"), None),
        Mode::new(
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        )
        .costed(mana("{1}"), None),
    ]))])
    .card();
