// Generated from the card store by `just card header`: notes go below the end marker.
//! Tales of the Ancestors {3}{U}
//! Sorcery
//!
//! Each player with fewer cards in hand than the player with the most cards in hand draws cards
//! equal to the difference.
//! Foretell {1}{U} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HAND: Amount = Amount::Count(&hand_of(&Players::You));
const MOST: Amount = Amount::Most(Players::EachPlayer, &HAND);
const THEIR_HAND: Amount = Amount::Count(&hand_of(&Players::ThatPlayer));

pub static CARD: CardDef = Printed::TalesOfTheAncestors
    .abilities(&[
        Ability::spell().effect(&with_saved_count(
            &MOST,
            &for_each_player(
                each_player(),
                &Effect::Draw {
                    player: that_player(),
                    count: Amount::Difference(&Amount::Carried, &THEIR_HAND),
                },
            ),
        )),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{1}{U}"))])
    .card();
