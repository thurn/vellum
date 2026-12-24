// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain's Defense {W}
//! Instant
//!
//! Target blocking creature gets +2/+2 until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread cd367401d5df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaptainsDefense
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Blocking]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
