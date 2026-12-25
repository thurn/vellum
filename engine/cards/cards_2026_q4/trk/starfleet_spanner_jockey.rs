// Generated from the card store by `just card header`: notes go below the end marker.
//! Starfleet Spanner Jockey {1}{U}
//! Creature — Human Artificer, 3/3
//!
//! Defender
//! As long as you've cast a noncreature spell this turn, this creature can attack as though it
//! didn't have defender.
// End of the generated card header.
// Provisional (unread 930959bbfe49, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarfleetSpannerJockey
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::rule_change(&attack_despite_defender(Objects::This)).only_if(
            &Condition::CastSpellThisTurn(
                Players::You,
                &Filter::Not(&Filter::Types(Types::CREATURE)),
            ),
        ),
    ])
    .card();
