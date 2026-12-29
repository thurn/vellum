// Generated from the card store by `just card header`: notes go below the end marker.
//! Kinsbaile Aspirant {W}
//! Creature — Kithkin Citizen, 2/1
//!
//! As an additional cost to cast this spell, behold a Kithkin or pay {2}. (To behold a Kithkin,
//! choose a Kithkin you control or reveal a Kithkin card from your hand.)
//! Whenever another creature you control enters, this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::KinsbaileAspirant
    .additional_cost(&[CostPart::OneOf(&[
        Cost::of_parts(&[CostPart::behold(&Filter::Subtype(Subtype::Kithkin))]),
        Cost::mana(ManaCost::generic(2)),
    ])])
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
