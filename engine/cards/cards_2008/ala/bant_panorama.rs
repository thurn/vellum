// Generated from the card store by `just card header`: notes go below the end marker.
//! Bant Panorama
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}, Sacrifice this land: Search your library for a basic Forest, Plains, or Island card,
//! put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Phase draft da1ffc931ad8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
