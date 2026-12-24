// Generated from the card store by `just card header`: notes go below the end marker.
//! Oashra Cultivator {G}
//! Creature — Human Druid, 0/3
//!
//! {2}{G}, {T}, Sacrifice this creature: Search your library for a basic land card, put it onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 173af24bedca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OashraCultivator
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{G}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Found::OntoBattlefieldTapped,
    ))])
    .card();
