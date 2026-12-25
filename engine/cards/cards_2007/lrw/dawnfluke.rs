// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawnfluke {3}{W}
//! Creature — Elemental, 0/3
//!
//! Flash
//! When this creature enters, prevent the next 3 damage that would be dealt to any target this
//! turn.
//! Evoke {W} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (unread 31254a7c2685, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Dawnfluke
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 3)),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{W}"),
        parts: &[],
    }])
    .card();
