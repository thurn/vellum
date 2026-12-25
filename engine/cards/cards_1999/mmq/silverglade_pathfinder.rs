// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverglade Pathfinder {1}{G}
//! Creature — Dryad Spellshaper, 1/1
//!
//! {1}{G}, {T}, Discard a card: Search your library for a basic land card, put that card onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread fe8dc2c2d74b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilvergladePathfinder
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{G}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Found::OntoBattlefieldTapped,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
