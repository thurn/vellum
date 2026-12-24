// Generated from the card store by `just card header`: notes go below the end marker.
//! Cogwork Wrestler {U}
//! Artifact Creature — Gnome, 1/2
//!
//! Flash
//! When this creature enters, target creature an opponent controls gets -2/-0 until end of turn.
// End of the generated card header.
// Provisional (unread 8ab8cb52e575, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CogworkWrestler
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
            &[Modification::ModifyPt(-2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
