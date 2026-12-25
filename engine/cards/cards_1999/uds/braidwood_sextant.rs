// Generated from the card store by `just card header`: notes go below the end marker.
//! Braidwood Sextant {1}
//! Artifact
//!
//! {2}, {T}, Sacrifice this artifact: Search your library for a basic land card, reveal that card,
//! put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread aef99abbe191, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BraidwoodSextant
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::RevealToHand,
            ),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();
