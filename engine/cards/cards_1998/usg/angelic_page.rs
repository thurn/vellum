// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Page {1}{W}
//! Creature — Angel Spirit, 1/1
//!
//! Flying
//! {T}: Target attacking or blocking creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 48b777252764: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelicPage
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
