// Generated from the card store by `just card header`: notes go below the end marker.
//! Thran Spider {3}
//! Artifact Creature — Spider, 2/4
//!
//! Reach
//! When this creature enters, you and target opponent each create a tapped Powerstone token.
//! {7}: Look at the top four cards of your library. You may reveal an artifact card from among them
//! and put it into your hand. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::ThranSpider
    .keywords(Keywords::REACH)
    .abilities(&[
        when_enters(&sequence(&[
            create_tapped_tokens(you(), &POWERSTONE, 1),
            create_tapped_tokens(target_player(), &POWERSTONE, 1),
        ]))
        .target(&TargetSpec::opponent()),
        Ability::activated(Cost::mana(mana("{7}"))).effect(&dig(
            you(),
            4,
            Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::ARTIFACT))),
            LibraryOrder::Random,
        )),
    ])
    .card()
    .creating(&[&POWERSTONE]);
