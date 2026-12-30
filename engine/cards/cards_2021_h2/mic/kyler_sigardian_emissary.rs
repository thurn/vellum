// Generated from the card store by `just card header`: notes go below the end marker.
//! Kyler, Sigardian Emissary {3}{G}{W}
//! Legendary Creature — Human Cleric, 2/2
//!
//! Whenever another Human you control enters, put a +1/+1 counter on Kyler.
//! Other Humans you control get +1/+1 for each counter on Kyler.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ON_KYLER: Amount = Amount::AllCounters(&Objects::This);

const HUMAN_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Human),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::KylerSigardianEmissary
    .abilities(&[
        Ability::triggered(&HUMAN_ENTERS)
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Human),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::pt_by(&ON_KYLER, &ON_KYLER, PtSigns::Plus)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
