// Generated from the card store by `just card header`: notes go below the end marker.
//! Corrupted Roots {B}
//! Enchantment — Aura
//!
//! Enchant Forest or Plains
//! Whenever enchanted land becomes tapped, its controller loses 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorruptedRoots
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Subtype(Subtype::Forest),
            Filter::Subtype(Subtype::Plains),
        ]))),
        Ability::triggered(&const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo) })
            .effect(&lose_life(controller_of(that_card()), 2)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
