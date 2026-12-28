// Generated from the card store by `just card header`: notes go below the end marker.
//! Icy Reception {1}{U}
//! Instant
//!
//! Choose one —
//! • Counter target creature or legendary spell unless its controller pays {3}.
//! • Target creature gets -5/-0 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcyReception
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &unless_its_controller_pays(&counter(target()), mana("{3}")),
            &[TargetSpec::one(
                TargetKind::Spell,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            )],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(-5, 0)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
    ]))])
    .card();
