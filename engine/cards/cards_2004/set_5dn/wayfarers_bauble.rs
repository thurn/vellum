// Generated from the card store by `just card header`: notes go below the end marker.
//! Wayfarer's Bauble {1}
//! Artifact
//!
//! {2}, {T}, Sacrifice this artifact: Search your library for a basic land card, put that card onto
//! the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread fbe18c2dc4de, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WayfarersBauble
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::OntoBattlefieldTapped,
            ),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
