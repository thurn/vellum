// Generated from the card store by `just card header`: notes go below the end marker.
//! Prophetic Flamespeaker {1}{R}{R}
//! Creature — Human Shaman, 1/3
//!
//! Double strike, trample
//! Whenever this creature deals combat damage to a player, exile the top card of your library. You
//! may play it this turn.
// End of the generated card header.
// Provisional (unread 92ce2eaac912, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PropheticFlamespeaker
    .keywords(Keywords::DOUBLE_STRIKE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
