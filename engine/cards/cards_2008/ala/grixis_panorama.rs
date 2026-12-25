// Generated from the card store by `just card header`: notes go below the end marker.
//! Grixis Panorama
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}, Sacrifice this land: Search your library for a basic Island, Swamp, or Mountain card,
//! put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 44be5bee282a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrixisPanorama
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &search(
                you(),
                Filter::All(&[
                    Filter::Supertypes(Supertypes::BASIC),
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Island),
                        Filter::Subtype(Subtype::Swamp),
                        Filter::Subtype(Subtype::Mountain),
                    ]),
                ]),
                Found::OntoBattlefieldTapped,
            ),
        ),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
