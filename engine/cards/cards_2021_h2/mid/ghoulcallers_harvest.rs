// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghoulcaller's Harvest {B}{G}
//! Sorcery
//!
//! Create X 2/2 black Zombie creature tokens with decayed, where X is half the number of creature
//! cards in your graveyard, rounded up. (A creature with decayed can't block. When it attacks,
//! sacrifice it at end of combat.)
//! Flashback {3}{B}{G} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ZOMBIE_DECAYED;

pub static CARD: CardDef = Printed::GhoulcallersHarvest
    .abilities(&[Ability::spell()
        .where_x()
        .effect(&create_tokens_arriving(
            you(),
            &ZOMBIE_DECAYED,
            Amount::Half {
                of: &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                round_up: true,
            },
            Arrival::NONE,
        ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{B}{G}"),
        parts: &[],
    }])
    .card()
    .creating(&[&ZOMBIE_DECAYED]);
