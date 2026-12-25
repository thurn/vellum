// Generated from the card store by `just card header`: notes go below the end marker.
//! Nivix Barrier {3}{U}
//! Creature — Illusion Wall, 0/4
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Defender (This creature can't attack.)
//! When this creature enters, target attacking creature gets -4/-0 until end of turn.
// End of the generated card header.
// Provisional (unread 1df70fd77a51, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NivixBarrier
    .keywords(Keywords::DEFENDER.union(Keywords::FLASH))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-4, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
