// Generated from the card store by `just card header`: notes go below the end marker.
//! Rust Scarab {4}{G}
//! Creature — Insect, 4/5
//!
//! Whenever this creature becomes blocked, you may destroy target artifact or enchantment defending
//! player controls.
// End of the generated card header.
// Provisional (unread 220652c4779c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RustScarab
    .abilities(&[Ability::triggered(&Trigger::BECOMES_BLOCKED)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            )
            .that_player_controls(),
        )
        .effect(&may(you(), &destroy(target())))])
    .card();
