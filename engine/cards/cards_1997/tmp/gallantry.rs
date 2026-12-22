// Generated from the card store by `just card header`: notes go below the end marker.
//! Gallantry {1}{W}
//! Instant
//!
//! Target blocking creature gets +4/+4 until end of turn.
//! Draw a card.
// End of the generated card header.
// Phase draft 524ebd3e92b2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gallantry
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Blocking]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(4, 4)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
