// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra Advocate {3}{W}
//! Creature — Angel, 2/2
//!
//! Flying
//! {T}: Target attacking or blocking creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread c4a9ab98d351, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerraAdvocate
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
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
