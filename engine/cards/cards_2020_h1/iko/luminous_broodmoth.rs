// Generated from the card store by `just card header`: notes go below the end marker.
//! Luminous Broodmoth {2}{W}{W}
//! Creature — Insect, 3/4
//!
//! Flying
//! Whenever a creature you control without flying dies, return it to the battlefield under its
//! owner's control with a flying counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Not(&Filter::Keywords(Keywords::FLYING)),
    ])),
);

pub static CARD: CardDef = Printed::LuminousBroodmoth
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&put_onto_battlefield(&PutOnto {
            counters: &[(CounterKind::Flying, Amount::Fixed(1))],
            ..onto_battlefield(that_card_from_your_graveyard())
        })),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
