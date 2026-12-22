// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword Dancer {1}{W}
//! Creature — Human Rebel, 1/2
//!
//! {W}{W}: Target attacking creature gets -1/-0 until end of turn.
// End of the generated card header.
// Phase draft 2fdc56667b63: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwordDancer
    .abilities(&[Ability::activated(Cost::mana(mana("{W}{W}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
