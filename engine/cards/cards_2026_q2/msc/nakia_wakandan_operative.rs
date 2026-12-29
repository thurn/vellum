// Generated from the card store by `just card header`: notes go below the end marker.
//! Nakia, Wakandan Operative {2}{G}
//! Legendary Creature — Human Warrior Hero, 3/3
//!
//! Reach
//! Whenever your commander enters, you become the monarch.
//! {2}, {T}: Put two +1/+1 counters on target creature or Vehicle. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Owned(&Players::You),
        Filter::Commander,
    ])),
);

pub static CARD: CardDef = Printed::NakiaWakandanOperative
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&become_monarch(you())),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Vehicle),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
