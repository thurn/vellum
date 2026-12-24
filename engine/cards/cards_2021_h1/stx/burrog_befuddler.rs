// Generated from the card store by `just card header`: notes go below the end marker.
//! Burrog Befuddler {1}{U}
//! Creature — Frog Wizard, 2/1
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, target creature an opponent controls gets -1/-0 until end of turn.
// End of the generated card header.
// Provisional (unread 98f19865e058, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurrogBefuddler
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
