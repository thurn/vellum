// Generated from the card store by `just card header`: notes go below the end marker.
//! Furious Resistance {R}
//! Instant
//!
//! Target blocking creature gets +3/+0 and gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 3f92bcd6340d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FuriousResistance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Blocking]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
