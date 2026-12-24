// Generated from the card store by `just card header`: notes go below the end marker.
//! Auriok Windwalker {3}{W}
//! Creature — Human Wizard, 2/3
//!
//! Flying
//! {T}: Attach target Equipment you control to target creature you control.
// End of the generated card header.
// Provisional (unread 45d7959fd645, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuriokWindwalker
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::Whose(&Players::You),
                ]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
        ])
        .effect(&attach(target(), nth_target(1)))])
    .card();
