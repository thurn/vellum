// Generated from the card store by `just card header`: notes go below the end marker.
//! The Ooze {2}
//! Legendary Artifact
//!
//! Whenever a creature you control with a +1/+1 counter on it leaves the battlefield, create a
//! Mutagen token for each +1/+1 counter on it. (A Mutagen token is an artifact with "{1}, {T},
//! Sacrifice this token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
//! {T}: Exile target card from a graveyard. Create a Mutagen token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MUTAGEN;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Leaves,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        with_counter(CounterKind::PlusOne),
    ])),
);

pub static CARD: CardDef = Printed::TheOoze
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens_arriving(
            you(),
            &MUTAGEN,
            Amount::Counters(Objects::TriggeredOn, CounterKind::PlusOne),
            Arrival::NONE,
        )),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&sequence(&[
                exile(target()),
                create_tokens(you(), &MUTAGEN, 1),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&MUTAGEN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
