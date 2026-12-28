// Generated from the card store by `just card header`: notes go below the end marker.
//! Windfall {2}{U}
//! Sorcery
//!
//! Each player discards their hand, then draws cards equal to the greatest number of cards a player
//! discarded this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Windfall
    .abilities(&[Ability::spell().effect(&sequence(&[
        discard_cards(hand_of(&each_player())),
        Effect::Draw {
            player: each_player(),
            count: Amount::Most(
                Players::EachPlayer,
                &Amount::DiscardedThisWayBy(Players::You),
            ),
        },
    ]))])
    .card();
