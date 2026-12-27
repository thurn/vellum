// Generated from the card store by `just card header`: notes go below the end marker.
//! Blade of the Bloodchief {1}
//! Artifact — Equipment
//!
//! Whenever a creature dies, put a +1/+1 counter on equipped creature. If equipped creature is a
//! Vampire, put two +1/+1 counters on it instead.
//! Equip {1}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladeOfTheBloodchief
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&if_else(
            Condition::Is(Objects::AttachedTo, Filter::Subtype(Subtype::Vampire)),
            &add_counters(Objects::AttachedTo, CounterKind::PlusOne, 2),
            &add_counters(Objects::AttachedTo, CounterKind::PlusOne, 1),
        )),
        Ability::equip(mana("{1}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
