// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Carriage {3}{B}{B}
//! Creature — Horse, 4/4
//!
//! Trample
//! This creature doesn't untap during your untap step.
//! Sacrifice a creature: Untap this creature. Activate only during your upkeep.
// End of the generated card header.
// Provisional (unread 99dfd13832cb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlackCarriage
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::Step(TurnStep::Upkeep),
        })
        .effect(&Effect::Untap(this())),
    ])
    .card();
