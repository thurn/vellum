// Generated from the card store by `just card header`: notes go below the end marker.
//! Pieces of the Puzzle {2}{U}
//! Sorcery
//!
//! Reveal the top five cards of your library. Put up to two instant and/or sorcery cards from among
//! them into your hand and the rest into your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PiecesOfThePuzzle
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(5),
        take: Taken::ChooseRevealed(&Choose {
            count: 2,
            up_to: true,
            filter: Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
            to: PutTo::Hand { reveal: false },
            different: None,
        }),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Graveyard,
    })])
    .card();
