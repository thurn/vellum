// Generated from the card store by `just card header`: notes go below the end marker.
//! Stone Haven Outfitter {1}{W}
//! Creature — Kor Artificer Ally, 2/2
//!
//! Equipped creatures you control get +1/+1.
//! Whenever an equipped creature you control dies, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EQUIPPED_CREATURES_YOU_CONTROL: Filter =
    Filter::All(&[creature_you_control(), Filter::Equipped]);
const TRIGGER_0: Trigger = Trigger::of(
    TriggerEvent::Dies,
    vellum_card::Subject::A(EQUIPPED_CREATURES_YOU_CONTROL),
);

pub static CARD: CardDef = Printed::StoneHavenOutfitter
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(EQUIPPED_CREATURES_YOU_CONTROL),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
