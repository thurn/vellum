// Generated from the card store by `just card header`: notes go below the end marker.
//! Ochre Jelly {X}{G}
//! Creature — Ooze, 0/0
//!
//! Trample
//! This creature enters with X +1/+1 counters on it.
//! Split — When this creature dies, if it had two or more +1/+1 counters on it, create a token
//! that's a copy of it at the beginning of the next end step. The token enters with half that many
//! +1/+1 counters on it, rounded down.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HAD_TWO: Condition = Condition::Compare(
    Amount::Counters(Objects::This, CounterKind::PlusOne),
    Comparison::AtLeast,
    Amount::Fixed(2),
);

/// "The token enters with half that many +1/+1 counters on it, rounded down."
static HALVED: Arrival = Arrival {
    counters: &[(
        CounterKind::PlusOne,
        Amount::Half {
            of: &Amount::Carried,
            round_up: false,
        },
    )],
    ..Arrival::NONE
};

pub static CARD: CardDef = Printed::OchreJelly
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::triggered(&Trigger::DIES)
            .only_if(&HAD_TWO)
            .effect(&delay_carrying_with(
                2,
                Amount::Counters(Objects::This, CounterKind::PlusOne),
                Objects::TriggeredOn,
            )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &create_copies_arriving(you(), carried_object(), Amount::Fixed(1), None, &HALVED),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(1, "Split")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
