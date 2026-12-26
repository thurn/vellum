// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderherd Migration {1}{G}
//! Sorcery
//!
//! As an additional cost to cast this spell, reveal a Dinosaur card from your hand or pay {1}.
//! Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderherdMigration
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Found::OntoBattlefieldTapped,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&CostPart::reveal(Filter::Subtype(Subtype::Dinosaur))),
        Cost::mana(ManaCost::generic(1)),
    ])])
    .card();
