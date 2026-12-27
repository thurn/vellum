// Generated from the card store by `just card header`: notes go below the end marker.
//! Sages of the Anima {3}{G}{U}
//! Creature — Elf Wizard, 3/4
//!
//! If you would draw a card, instead reveal the top three cards of your library. Put all creature
//! cards revealed this way into your hand and the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SagesOfTheAnima
    .abilities(&[
        Ability::replacing(&Replacement::draws(Players::You)).effect(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(3),
            take: Taken::ChooseRevealed(&Choose {
                count: u8::MAX,
                up_to: false,
                filter: Filter::Types(Types::CREATURE),
                to: PutTo::Hand { reveal: false },
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Any),
        }),
    ])
    .card();
