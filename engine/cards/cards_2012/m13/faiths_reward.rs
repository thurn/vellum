// Generated from the card store by `just card header`: notes go below the end marker.
//! Faith's Reward {3}{W}
//! Instant
//!
//! Return to the battlefield all permanent cards in your graveyard that were put there from the
//! battlefield this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaithsReward
    .abilities(&[Ability::spell().effect(&return_to_battlefield(cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::All(&[
            Filter::Types(Types::PERMANENT),
            Filter::PutIntoGraveyardThisTurn {
                from: Some(Zone::Battlefield),
            },
        ]),
    )))])
    .card();
