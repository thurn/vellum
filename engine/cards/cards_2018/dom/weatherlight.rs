// Generated from the card store by `just card header`: notes go below the end marker.
//! Weatherlight {4}
//! Legendary Artifact — Vehicle, 4/5
//!
//! Flying
//! Whenever Weatherlight deals combat damage to a player, look at the top five cards of your
//! library. You may reveal a historic card from among them and put it into your hand. Put the rest
//! on the bottom of your library in a random order. (Artifacts, legendaries, and Sagas are
//! historic.)
//! Crew 3
// End of the generated card header.
// Provisional (unread 0002f5bf0982, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Weatherlight
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&dig(
            you(),
            5,
            Taken::Choose(&may_reveal_into_hand(Filter::Historic)),
            LibraryOrder::Random,
        )),
        Ability::crew(3),
    ])
    .card();
