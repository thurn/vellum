// Generated from the card store by `just card header`: notes go below the end marker.
//! Rimefire Torque {1}{U}
//! Artifact
//!
//! As this artifact enters, choose a creature type.
//! Whenever a permanent you control of the chosen type enters, put a charge counter on this
//! artifact.
//! {T}, Remove three charge counters from this artifact: When you next cast an instant or sorcery
//! spell this turn, copy it. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Whose(&Players::You),
        Filter::Chosen(ChosenKind::CreatureType),
    ])),
);

pub static CARD: CardDef = Printed::RimefireTorque
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove_n(CounterKind::Charge, 3),
        ]))
        .effect(&delay(3)),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .wordings(&[Wording::of(2)
        .joined(&[Join::Stop])
        .refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
