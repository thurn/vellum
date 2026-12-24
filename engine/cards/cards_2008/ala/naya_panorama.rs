// Generated from the card store by `just card header`: notes go below the end marker.
//! Naya Panorama
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}, Sacrifice this land: Search your library for a basic Mountain, Forest, or Plains card,
//! put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread a6165ff2d86f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NayaPanorama
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &search(
                you(),
                Filter::All(&[
                    Filter::Supertypes(Supertypes::BASIC),
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Mountain),
                        Filter::Subtype(Subtype::Forest),
                        Filter::Subtype(Subtype::Plains),
                    ]),
                ]),
                Found::OntoBattlefieldTapped,
            ),
        ),
    ])
    .card();
