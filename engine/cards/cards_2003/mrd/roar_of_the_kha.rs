// Generated from the card store by `just card header`: notes go below the end marker.
//! Roar of the Kha {1}{W}
//! Instant
//!
//! Choose one —
//! • Creatures you control get +1/+1 until end of turn.
//! • Untap all creatures you control.
//! Entwine {1}{W} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoarOfTheKha
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                permanents(creature_you_control()),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
        Mode::new(&Effect::Untap(permanents(creature_you_control())), &[]),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{1}{W}"),
        parts: &[],
    }])
    .card();
