// Generated from the card store by `just card header`: notes go below the end marker.
//! Encroaching Wastes
//! Land
//!
//! {T}: Add {C}.
//! {4}, {T}, Sacrifice this land: Destroy target nonbasic land.
// End of the generated card header.
// Provisional (unread fb3aa8485357, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EncroachingWastes
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
