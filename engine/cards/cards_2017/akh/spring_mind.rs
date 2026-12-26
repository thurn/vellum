// Generated from the card store by `just card header`: notes go below the end marker.
//! Spring {2}{G}
//! Sorcery
//!
//! Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
//!
//! Mind {4}{U}{U}
//! Instant
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Draw two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SpringMind,
    PrintedShape::Spring,
    &[
        Printed::Spring.abilities(&[Ability::spell().effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        ))]),
        Printed::Mind
            .abilities(&[Ability::spell().effect(&draw(you(), 2))])
            .casting(&[CastingOption::Aftermath]),
    ],
);
