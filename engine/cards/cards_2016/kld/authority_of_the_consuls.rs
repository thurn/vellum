// Generated from the card store by `just card header`: notes go below the end marker.
//! Authority of the Consuls {W}
//! Enchantment
//!
//! Creatures your opponents control enter tapped.
//! Whenever a creature an opponent controls enters, you gain 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::AuthorityOfTheConsuls
    .abilities(&[
        Ability::replacing(&Replacement::enter_tapped(&Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]))),
        Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
