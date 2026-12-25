// Generated from the card store by `just card header`: notes go below the end marker.
//! Illicit Masquerade {3}{B}
//! Enchantment
//!
//! Flash
//! When this enchantment enters, put an impostor counter on each creature you control.
//! Whenever a creature you control with an impostor counter on it dies, exile it. Return up to one
//! other target creature card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        with_counter(CounterKind::Impostor),
    ])),
);

pub static CARD: CardDef = Printed::IllicitMasquerade
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::Impostor,
            1,
        )),
        Ability::triggered(&TRIGGER_0)
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other_than_that(),
            )
            .effect(&sequence(&[
                exile(that_card_from_your_graveyard()),
                return_to_battlefield(target()),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
