// Generated from the card store by `just card header`: notes go below the end marker.
//! Oath of Druids {1}{G}
//! Enchantment
//!
//! At the beginning of each player's upkeep, that player chooses target player who controls more
//! creatures than they do and is their opponent. The first player may reveal cards from the top of
//! their library until they reveal a creature card. If the first player does, that player puts that
//! card onto the battlefield and all other cards revealed this way into their graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OathOfDruids
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .target(&TargetSpec::their_opponent_controlling_more(
                Types::CREATURE,
            ))
            .effect(&may(
                Players::ThatPlayer,
                &reveal_until_then(
                    Players::ThatPlayer,
                    creature(),
                    &Revealed::new(PutTo::Battlefield { tapped: false }, LibraryRest::Graveyard),
                ),
            )),
    ])
    .card();
