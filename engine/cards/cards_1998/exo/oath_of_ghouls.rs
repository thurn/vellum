// Generated from the card store by `just card header`: notes go below the end marker.
//! Oath of Ghouls {1}{B}
//! Enchantment
//!
//! At the beginning of each player's upkeep, that player chooses target player whose graveyard has
//! fewer creature cards in it than their graveyard does and is their opponent. The first player may
//! return a creature card from their graveyard to their hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The creature cards in a player's graveyard, read with that player as "you".
const CREATURE_CARDS: Amount =
    Amount::Count(&cards_in(Zone::Graveyard, &Players::You, creature()));

pub static CARD: CardDef = Printed::OathOfGhouls
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .target(&TargetSpec::opponent_of_carried_with_fewer(&CREATURE_CARDS))
            .effect(&may(
                Players::ThatPlayer,
                &sequence(&[
                    choose_cards_among(
                        Players::ThatPlayer,
                        cards_in(Zone::Graveyard, &Players::ThatPlayer, creature()),
                        1,
                    ),
                    return_to_hand(those()),
                ]),
            )),
    ])
    .card();
