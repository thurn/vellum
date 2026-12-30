// Generated from the card store by `just card header`: notes go below the end marker.
//! Ivory Charm {W}
//! Instant
//!
//! Choose one —
//! • All creatures get -2/-0 until end of turn.
//! • Tap target creature.
//! • Prevent the next 1 damage that would be dealt to any target this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IvoryCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                permanents(Filter::Types(Types::CREATURE)),
                &[Modification::ModifyPt(-2, 0)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
        Mode::new(&Effect::Tap(target()), &[TargetSpec::creature()]),
        Mode::new(
            &prevent_next_damage_to_any_target(1),
            &[TargetSpec::any_target()],
        ),
    ]))])
    .card();
