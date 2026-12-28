// Generated from the card store by `just card header`: notes go below the end marker.
//! Spreading Algae {G}
//! Enchantment — Aura
//!
//! Enchant Swamp
//! When enchanted land becomes tapped, destroy it.
//! When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpreadingAlgae
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Subtype(Subtype::Swamp))),
        Ability::triggered(&const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo) })
            .effect(&destroy(that_card())),
        Ability::triggered(&Trigger::DIES).effect(&return_to_hand(that_card_from_your_graveyard())),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(1, Reference::It)]),
        Wording::of(2).refers(&[(1, Reference::It), (2, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
