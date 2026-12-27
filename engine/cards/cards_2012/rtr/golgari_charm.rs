// Generated from the card store by `just card header`: notes go below the end marker.
//! Golgari Charm {B}{G}
//! Instant
//!
//! Choose one —
//! • All creatures get -1/-1 until end of turn.
//! • Destroy target enchantment.
//! • Regenerate each creature you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GolgariCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                permanents(creature()),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT))],
        ),
        Mode::new(&regenerate(permanents(creature_you_control())), &[]),
    ]))])
    .card();
