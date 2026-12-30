// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootwater Thief {1}{U}
//! Creature — Merfolk Rogue, 1/2
//!
//! {U}: This creature gains flying until end of turn.
//! Whenever this creature deals combat damage to a player, you may pay {2}. If you do, search that
//! player's library for a card and exile it, then the player shuffles.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootwaterThief
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_pay_cost(you(), Cost::mana(mana("{2}"))),
            if_then(
                Condition::Did,
                &Effect::SearchZones {
                    searcher: Players::You,
                    owner: &Players::ThatPlayer,
                    zones: &[Zone::Library],
                    filter: Filter::Any,
                    count: Amount::Fixed(1),
                    found: Found::Exile,
                    either: false,
                },
            ),
        ])),
    ])
    .card();
