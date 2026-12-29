// Generated from the card store by `just card header`: notes go below the end marker.
//! Council of Reeds {2}{U}
//! Legendary Creature — Human Scientist Hero, 2/2
//!
//! The "legend rule" doesn't apply to creatures you control.
//! At the beginning of combat on your turn, if you've cast a noncreature spell this turn, create a
//! token that's a copy of Council of Reeds.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CouncilOfReeds
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::LegendRule(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::CastSpellThisTurn(
                Players::You,
                &Filter::Not(&Filter::Types(Types::CREATURE)),
            ))
            .effect(&create_copy(you(), this())),
    ])
    .card();
