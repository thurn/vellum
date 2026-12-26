// Generated from the card store by `just card header`: notes go below the end marker.
//! Ziatora's Envoy {1}{B}{R}{G}
//! Creature — Lizard Warrior, 5/4
//!
//! Trample
//! Whenever this creature deals combat damage to a player, look at the top card of your library.
//! You may play a land from the top of your library or cast a spell with mana value less than or
//! equal to the damage dealt from the top of your library without paying its mana cost. If you
//! don't, put that card into your hand.
//! Blitz {2}{B}{R}{G}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TOP_CARD: Objects = top_of_library(&Players::You, 1);

pub static CARD: CardDef = Printed::ZiatorasEnvoy
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            look_at(you(), TOP_CARD),
            Effect::MayCast {
                player: you(),
                card: TOP_CARD,
                terms: &CastTerms::FREE,
                // Below one more than the damage: equal or less.
                free_below: Some(Amount::Plus(1, &Amount::Carried)),
                copy: false,
                face: CastFace::Played,
                within_x: false,
                any_number: false,
                instead: None,
            },
            if_then(Condition::Not(&Condition::Did), &return_to_hand(TOP_CARD)),
        ])),
        Ability::blitz(),
        Ability::BLITZ_DRAW,
    ])
    .casting(&[CastingOption::Blitz {
        cost: mana("{2}{B}{R}{G}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
