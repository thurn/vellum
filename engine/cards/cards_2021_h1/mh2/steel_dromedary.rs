// Generated from the card store by `just card header`: notes go below the end marker.
//! Steel Dromedary {3}
//! Artifact Creature — Camel, 2/2
//!
//! This creature enters tapped with two +1/+1 counters on it.
//! This creature doesn't untap during your untap step if it has a +1/+1 counter on it.
//! At the beginning of combat on your turn, you may move a +1/+1 counter from this creature onto
//! target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteelDromedary
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        ))
        .in_paragraph_before(),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Is(
            Objects::This,
            with_counter(CounterKind::PlusOne),
        )),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &move_counter(CounterKind::PlusOne, this(), target()),
            )),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(2).refers(&[(1, Reference::It), (2, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
