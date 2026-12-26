// Generated from the card store by `just card header`: notes go below the end marker.
//! Lhurgoyf {2}{G}{G}
//! Creature — Lhurgoyf, */1+*
//!
//! Lhurgoyf's power is equal to the number of creature cards in all graveyards and its toughness is
//! equal to that number plus 1.
// End of the generated card header.
// Provisional (unread 641fc33e15be, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lhurgoyf
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::EachPlayer,
                Filter::Types(Types::CREATURE),
            )),
            &Amount::Plus(
                1,
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::EachPlayer,
                    Filter::Types(Types::CREATURE),
                )),
            ),
        )],
    })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
