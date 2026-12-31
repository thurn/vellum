// Generated from the card store by `just card header`: notes go below the end marker.
//! Island Fish Jasconius {4}{U}{U}{U}
//! Creature — Fish, 6/8
//!
//! This creature doesn't untap during your untap step.
//! At the beginning of your upkeep, you may pay {U}{U}{U}. If you do, untap this creature.
//! This creature can't attack unless defending player controls an Island.
//! When you control no Islands, sacrifice this creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IslandFishJasconius
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_pay(you(), mana("{U}{U}{U}")),
            if_then(if_you_do(), &Effect::Untap(this())),
        ])),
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
