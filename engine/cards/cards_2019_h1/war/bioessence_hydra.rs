// Generated from the card store by `just card header`: notes go below the end marker.
//! Bioessence Hydra {3}{G}{U}
//! Creature — Hydra Mutant, 4/4
//!
//! Trample
//! This creature enters with a +1/+1 counter on it for each loyalty counter on planeswalkers you
//! control.
//! Whenever one or more loyalty counters are put on planeswalkers you control, put that many +1/+1
//! counters on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::counters_put_on_any(
    Some(CounterKind::Loyalty),
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::PLANESWALKER),
        Filter::Whose(&Players::You),
    ])),
);
static LOYALTY_ON_YOURS: Amount = Amount::Counters(
    permanents(Filter::All(&[Filter::Types(Types::PLANESWALKER), yours()])),
    CounterKind::Loyalty,
);

pub static CARD: CardDef = Printed::BioessenceHydra
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &LOYALTY_ON_YOURS,
        )),
        Ability::triggered(&TRIGGER_0).effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Carried,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HYDRA: &str = Card::BioessenceHydra;
    const NARSET: &str = Card::NarsetParterOfVeils;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Bioessence Hydra counts the loyalty counters of your planeswalkers")
                .interaction(&[NARSET])
                .hand(P0, &[HYDRA])
                .battlefield(
                    P0,
                    &[
                        NARSET,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .actions(&[
                    ME.casts(HYDRA),
                    Resolve,
                    ME.counters(HYDRA, CounterKind::PlusOne, 5),
                    ME.pt(HYDRA, 9, 9),
                ]),
        ];
}
