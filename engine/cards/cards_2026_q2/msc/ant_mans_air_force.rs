// Generated from the card store by `just card header`: notes go below the end marker.
//! Ant-Man's Air Force {1}{U}
//! Creature — Insect, 2/1
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Whenever this creature attacks, up to one target creature gets -1/-0 until end of turn.
// End of the generated card header.
// Provisional (unread 671c8c89cf28, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AntMansAirForce
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
