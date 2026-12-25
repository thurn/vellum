// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampant Growth {1}{G}
//! Sorcery
//!
//! Search your library for a basic land card, put that card onto the battlefield tapped, then
//! shuffle.
// End of the generated card header.
// Provisional (unread 0fa63fc0b780, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RampantGrowth
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Found::OntoBattlefieldTapped,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
