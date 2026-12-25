// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifespinner {3}{G}
//! Creature — Spirit, 3/3
//!
//! {T}, Sacrifice three Spirits: Search your library for a legendary Spirit permanent card, put it
//! onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread af6646799315, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lifespinner
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice_n(Filter::Subtype(Subtype::Spirit), 3),
    ]))
    .effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::PERMANENT),
            Filter::All(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]),
        ]),
        Found::OntoBattlefield,
    ))])
    .card();
