// Generated from the card store by `just card header`: notes go below the end marker.
//! Perilous Forays {3}{G}{G}
//! Enchantment
//!
//! {1}, Sacrifice a creature: Search your library for a land card with a basic land type, put it
//! onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 014b61b9ff69, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PerilousForays
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Plains),
                Filter::Subtype(Subtype::Island),
                Filter::Subtype(Subtype::Swamp),
                Filter::Subtype(Subtype::Mountain),
                Filter::Subtype(Subtype::Forest),
            ]),
        ]),
        Found::OntoBattlefieldTapped,
    ))])
    .card();
