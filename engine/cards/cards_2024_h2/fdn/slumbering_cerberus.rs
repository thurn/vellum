// Generated from the card store by `just card header`: notes go below the end marker.
//! Slumbering Cerberus {1}{R}
//! Creature — Dog, 4/2
//!
//! This creature doesn't untap during your untap step.
//! Morbid — At the beginning of each end step, if a creature died this turn, untap this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlumberingCerberus
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&Effect::Untap(this())),
    ])
    .flavor_words(&[FlavorWord::new(1, "Morbid")])
    .card();

