// Generated from the card store by `just card header`: notes go below the end marker.
//! Evolutionary Leap {1}{G}
//! Enchantment
//!
//! {G}, Sacrifice a creature: Reveal cards from the top of your library until you reveal a creature
//! card. Put that card into your hand and the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (unread 6b08e0caa064, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvolutionaryLeap
    .abilities(&[Ability::activated(Cost::of(
        mana("{G}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&reveal_until_then(
        you(),
        Filter::Types(Types::CREATURE),
        &Revealed {
            found: PutTo::Hand { reveal: false },
            rest: LibraryRest::Bottom(LibraryOrder::Random),
            matches: 1,
        },
    ))])
    .card();
