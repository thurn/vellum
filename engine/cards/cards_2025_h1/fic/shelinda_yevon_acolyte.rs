// Generated from the card store by `just card header`: notes go below the end marker.
//! Shelinda, Yevon Acolyte {G}{W}
//! Legendary Creature — Human Cleric, 2/2
//!
//! Lifelink
//! Whenever another creature you control enters, put a +1/+1 counter on that creature if its power
//! is less than Shelinda's power. Otherwise, put a +1/+1 counter on Shelinda.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ShelindaYevonAcolyte
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&if_else(
        Condition::Compare(
            Amount::Power(Objects::TriggeredOn),
            Comparison::LessThan,
            Amount::Power(Objects::This),
        ),
        &add_counters(that_card(), CounterKind::PlusOne, 1),
        &add_counters(this(), CounterKind::PlusOne, 1),
    ))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
        (2, Reference::Name),
        (3, Reference::Name),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
