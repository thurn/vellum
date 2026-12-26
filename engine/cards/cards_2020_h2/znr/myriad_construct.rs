// Generated from the card store by `just card header`: notes go below the end marker.
//! Myriad Construct {4}
//! Artifact Creature — Construct, 4/4
//!
//! Kicker {3}
//! If this creature was kicked, it enters with a +1/+1 counter on it for each nonbasic land your
//! opponents control.
//! When this creature becomes the target of a spell, sacrifice it and create a number of 1/1
//! colorless Construct artifact creature tokens equal to its power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Myriad Construct
static CONSTRUCT: CardDef = Token::ConstructTokenC11.card();

const THEIR_NONBASIC_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
    Filter::Whose(&Players::EachOpponent),
])));

pub static CARD: CardDef = Printed::MyriadConstruct
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &THEIR_NONBASIC_LANDS,
        ))
        .only_if(&Condition::Paid(CastingKind::Kicker)),
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL).effect(&sequence(&[
            sacrifice(Objects::Matching(
                &Objects::This,
                Filter::Whose(&Players::You),
            )),
            create_tokens_arriving(
                you(),
                &CONSTRUCT,
                Amount::Power(Objects::This),
                Arrival::NONE,
            ),
        ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It), (2, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}"),
        min_x: 0,
        parts: &[],
    }])
    .card()
    .creating(&[&CONSTRUCT]);
