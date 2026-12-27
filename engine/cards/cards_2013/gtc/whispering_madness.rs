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

/// The number is that of cards discarded, counted by the hand each left, so a player who can't
/// be made to discard adds nothing to it.
pub static CARD: CardDef = Printed::WhisperingMadness
    .abilities(&[Ability::spell().effect(&sequence(&[
        discard_cards(hand_of(&each_player())),
        Effect::Draw {
            player: each_player(),
            count: Amount::Most(
                Players::EachPlayer,
                &Amount::DiscardedThisWayBy(Players::You),
            ),
        },
        cipher(),
    ]))])
    .card();
