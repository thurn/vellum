// Generated from the card store by `just card header`: notes go below the end marker.
//! Scion of Halaster {1}{B}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "The first time you would draw a card each turn, instead look
//! at the top two cards of your library. Put one of them into your graveyard and the other back on
//! top of your library. Then draw a card."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ONE_TO_GRAVEYARD: Choose = Choose {
    count: 1,
    up_to: false,
    filter: Filter::Any,
    to: PutTo::Graveyard,
    different: None,
};

pub static CARD: CardDef = Printed::ScionOfHalaster
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::replacing(&Replacement::first_draw_each_turn(Players::You)).effect(&sequence(&[
            dig_looking(
                you(),
                Amount::Fixed(2),
                Taken::Choose(&ONE_TO_GRAVEYARD),
                LibraryRest::Top,
            ),
            draw(you(), 1),
        ])),
    ])
    .card();
