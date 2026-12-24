// Generated from the card store by `just card header`: notes go below the end marker.
//! Silumgar's Command {3}{U}{B}
//! Instant
//!
//! Choose two —
//! • Counter target noncreature spell.
//! • Return target permanent to its owner's hand.
//! • Target creature gets -3/-3 until end of turn.
//! • Destroy target planeswalker.
// End of the generated card header.
// Provisional (unread 85844114fd46, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilumgarsCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &counter(target()),
                &[TargetSpec::one(
                    TargetKind::Spell,
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                )],
            ),
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(TargetKind::Permanent, Filter::Any)],
            ),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(-3, -3)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::PLANESWALKER),
                )],
            ),
        ],
    ))])
    .card();
