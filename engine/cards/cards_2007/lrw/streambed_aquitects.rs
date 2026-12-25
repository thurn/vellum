// Generated from the card store by `just card header`: notes go below the end marker.
//! Streambed Aquitects {1}{U}{U}
//! Creature — Merfolk Scout, 2/3
//!
//! {T}: Target Merfolk creature gets +1/+1 and gains islandwalk until end of turn. (It can't be
//! blocked as long as defending player controls an Island.)
//! {T}: Target land becomes an Island until end of turn.
// End of the generated card header.
// Provisional (unread 8db681a45639, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StreambedAquitects
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Merfolk),
                ]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::ISLANDWALK),
                ],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&modify(
                target(),
                &[Modification::SetLandTypes(BasicLandTypes::ISLAND)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
