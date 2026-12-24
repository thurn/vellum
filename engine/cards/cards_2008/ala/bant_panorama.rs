// Generated from the card store by `just card header`: notes go below the end marker.
//! Bant Panorama
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}, Sacrifice this land: Search your library for a basic Forest, Plains, or Island card,
//! put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread da1ffc931ad8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BantPanorama
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &search(
                you(),
                Filter::All(&[
                    Filter::Supertypes(Supertypes::BASIC),
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Forest),
                        Filter::Subtype(Subtype::Plains),
                        Filter::Subtype(Subtype::Island),
                    ]),
                ]),
                Found::OntoBattlefieldTapped,
            ),
        ),
    ])
    .card();
