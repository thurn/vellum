// Generated from the card store by `just card header`: notes go below the end marker.
//! Stoneshock Giant {3}{R}{R}
//! Creature — Giant, 5/4
//!
//! {6}{R}{R}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and
//! it becomes monstrous.)
//! When this creature becomes monstrous, creatures without flying your opponents control can't
//! block this turn.
// End of the generated card header.
// Provisional (unread ca88619dbc66, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoneshockGiant
    .abilities(&[
        Ability::activated(Cost::mana(mana("{6}{R}{R}"))).effect(&monstrosity(3)),
        Ability::triggered(&Trigger::BECOMES_MONSTROUS).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Block(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ]))),
                when: When::Never,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
