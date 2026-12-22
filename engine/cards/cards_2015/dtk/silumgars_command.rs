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
// Phase draft 453643dadb8c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilumgarsCommand
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::exactly(2),
        repeat: false,
        extra: None,
        modes: &[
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
        spree: false,
    })])
    .card();
