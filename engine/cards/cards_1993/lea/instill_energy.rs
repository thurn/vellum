// Generated from the card store by `just card header`: notes go below the end marker.
//! Instill Energy {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can attack as though it had haste.
//! {0}: Untap enchanted creature. Activate only during your turn and only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InstillEnergy
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&attack_as_though_hasty(Objects::AttachedTo, None)),
        Ability::activated(Cost::mana(ManaCost::NONE))
            .once_each_turn()
            .during_your_turn()
            .effect(&Effect::Untap(Objects::AttachedTo)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
