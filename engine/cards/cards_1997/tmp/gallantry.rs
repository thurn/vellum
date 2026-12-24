// Generated from the card store by `just card header`: notes go below the end marker.
//! Gallantry {1}{W}
//! Instant
//!
//! Target blocking creature gets +4/+4 until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 524ebd3e92b2, rulings, ui): `just set debt` says what is left to settle.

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
