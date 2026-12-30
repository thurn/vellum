// Generated from the card store by `just card header`: notes go below the end marker.
//! Saprazzan Breaker {4}{U}
//! Creature — Beast, 3/3
//!
//! {U}: Mill a card. If a land card was milled this way, this creature can't be blocked this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;


static MILLED_LAND: Objects = Objects::Matching(&Objects::Milled, Filter::Types(Types::LAND));

pub static CARD: CardDef = Printed::SaprazzanBreaker
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}"))).effect(&sequence(&[
            mill(you(), 1),
            if_then(
                exists(&MILLED_LAND),
                &change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(this()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ),
        ])),
    ])
    .card();
