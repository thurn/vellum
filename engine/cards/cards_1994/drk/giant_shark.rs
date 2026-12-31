// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Shark {5}{U}
//! Creature — Shark, 4/4
//!
//! This creature can't attack unless defending player controls an Island.
//! Whenever this creature blocks or becomes blocked by a creature that has been dealt damage this
//! turn, this creature gets +2/+0 and gains trample until end of turn.
//! When you control no Islands, sacrifice this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DAMAGED: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::DealtDamageThisTurn,
]);

pub static CARD: CardDef = Printed::GiantShark
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&permanents_controlled_by(
                &Players::DefendingPlayer,
                Filter::Subtype(Subtype::Island),
            )),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))),
        Ability::triggered(&const { Trigger::blocks_or_becomes_blocked_by(&DAMAGED) }).effect(
            &modify(
                this(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
        ),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Island),
                yours(),
            ]))),
            Comparison::Equal,
            Amount::Fixed(0),
        )))
        .effect(&sacrifice(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
