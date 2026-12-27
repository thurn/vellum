// Generated from the card store by `just card header`: notes go below the end marker.
//! Whispering Madness {2}{U}{B}
//! Sorcery
//!
//! Each player discards their hand, then draws cards equal to the greatest number of cards a player
//! discarded this way.
//! Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that
//! creature deals combat damage to a player, its controller may cast a copy of the encoded card
//! without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The cards in one player's hand, counted for each player in turn.
const OWN_HAND: Objects = hand_of(&Players::You);

/// The greatest number is found before any hand is discarded. In the shared-deck format a
/// graveyard has no owner of its own, so the hands are counted and not the discarded cards.
pub static CARD: CardDef = Printed::WhisperingMadness
    .abilities(&[Ability::spell().effect(&sequence(&[
        with_saved_count(
            &Amount::Most(Players::EachPlayer, &Amount::Count(&OWN_HAND)),
            &sequence(&[
                discard_cards(hand_of(&each_player())),
                Effect::Draw {
                    player: each_player(),
                    count: Amount::Carried,
                },
            ]),
        ),
        cipher(),
    ]))])
    .card();
