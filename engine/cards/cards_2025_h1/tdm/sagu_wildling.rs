// Generated from the card store by `just card header`: notes go below the end marker.
//! Sagu Wildling {4}{G}
//! Creature — Dragon, 3/3
//!
//! Flying
//! When this creature enters, you gain 3 life.
//!
//! Roost Seek {G}
//! Sorcery — Omen
//!
//! Search your library for a basic land card, reveal it, put it into your hand, then shuffle. (Also
//! shuffle this card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SaguWildling,
    PrintedShape::SaguWildling,
    &[
        Printed::SaguWildling
            .keywords(Keywords::FLYING)
            .abilities(&[when_enters(&gain_life(you(), 3))]),
        Printed::RoostSeek.abilities(&[Ability::spell().effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        ))]),
    ],
);
