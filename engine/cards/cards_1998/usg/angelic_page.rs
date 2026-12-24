// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Page {1}{W}
//! Creature — Angel Spirit, 1/1
//!
//! Flying
//! {T}: Target attacking or blocking creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 48b777252764, rulings, ui): `just set debt` says what is left to settle.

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
