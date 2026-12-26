// Generated from the card store by `just card header`: notes go below the end marker.
//! Cavalier of Gales {2}{U}{U}{U}
//! Creature — Elemental Knight, 5/5
//!
//! Flying
//! When this creature enters, draw three cards, then put two cards from your hand on top of your
//! library in any order.
//! When this creature dies, shuffle it into its owner's library, then scry 2. (Look at the top two
//! cards of your library, then put any number of them on the bottom and the rest on top in any
//! order.)
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CavalierOfGales
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 3), put_back(you(), 2)])),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            shuffle_into(
                Players::OwnerOf(that_card_from_your_graveyard()),
                that_card_from_your_graveyard(),
            ),
            scry(you(), 2),
        ])),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::Then]),
        Wording::of(1)
            .joined(&[Join::Then])
            .refers(&[(1, Reference::It), (2, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
