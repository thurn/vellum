// Generated from the card store by `just card header`: notes go below the end marker.
//! Davvol, Evincar of Rath {2}{B}{G}
//! Legendary Creature — Phyrexian Noble, 2/2
//!
//! Whenever another creature you control enters, you lose 1 life and add {B}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[creature(), yours()])),
);

pub static CARD: CardDef = Printed::DavvolEvincarOfRath
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        lose_life(you(), 1),
        add_mana_of_kind(you(), ManaColor::Black, Amount::Fixed(1)),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
