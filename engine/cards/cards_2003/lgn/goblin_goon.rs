// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Goon {3}{R}
//! Creature — Goblin Mutant, 6/6
//!
//! This creature can't attack unless you control more creatures than defending player.
//! This creature can't block unless you control more creatures than attacking player.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MINE: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
])));
/// The attacking player is the player whose turn it is (CR 506.2).
const ATTACKING: Players = Players::Who(&Players::EachPlayer, &Condition::TurnOf(Players::You));

pub static CARD: CardDef = Printed::GoblinGoon
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            MINE,
            Comparison::AtLeast,
            Amount::Plus(
                1,
                &Amount::Count(&permanents_controlled_by(
                    &Players::DefendingPlayer,
                    Filter::Types(Types::CREATURE),
                )),
            ),
        ))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            MINE,
            Comparison::AtLeast,
            Amount::Plus(
                1,
                &Amount::Count(&permanents_controlled_by(
                    &ATTACKING,
                    Filter::Types(Types::CREATURE),
                )),
            ),
        ))),
    ])
    .card();
