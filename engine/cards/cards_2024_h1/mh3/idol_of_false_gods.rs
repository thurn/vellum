// Generated from the card store by `just card header`: notes go below the end marker.
//! Idol of False Gods {2}
//! Kindred Artifact — Eldrazi
//!
//! {1}{C}, {T}: Create a 0/1 colorless Eldrazi Spawn creature token with "Sacrifice this token: Add
//! {C}."
//! Whenever another Eldrazi you control dies, put a +1/+1 counter on this artifact.
//! As long as this artifact has eight or more +1/+1 counters on it, it's a 0/0 creature in addition
//! to its other types and it has annihilator 2.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

const ANOTHER_ELDRAZI_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Eldrazi),
        Filter::Whose(&Players::You),
    ])),
);

/// "This artifact has eight or more +1/+1 counters on it".
const EIGHT_COUNTERS: Condition = Condition::Compare(
    Amount::Counters(Objects::This, CounterKind::PlusOne),
    Comparison::AtLeast,
    Amount::Fixed(8),
);

pub static CARD: CardDef = Printed::IdolOfFalseGods
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{C}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &ELDRAZI_SPAWN,
            1,
        )),
        Ability::triggered(&ANOTHER_ELDRAZI_DIES).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(EIGHT_COUNTERS),
            modifications: &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                Modification::grant(0),
            ],
        }),
    ])
    .grants(&[Ability::annihilator(2)])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
