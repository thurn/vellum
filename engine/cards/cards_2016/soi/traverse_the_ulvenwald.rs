// Generated from the card store by `just card header`: notes go below the end marker.
//! Traverse the Ulvenwald {G}
//! Sorcery
//!
//! Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
//! Delirium — If there are four or more card types among cards in your graveyard, instead search
//! your library for a creature or land card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DELIRIUM: Condition = Condition::Compare(
    Amount::CardTypesAmong(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::TraverseTheUlvenwald
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .abilities(&[Ability::spell().effect(&if_else(
        DELIRIUM,
        &search(
            you(),
            Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
            Found::RevealToHand,
        ),
        &search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        ),
    ))])
    .card();
