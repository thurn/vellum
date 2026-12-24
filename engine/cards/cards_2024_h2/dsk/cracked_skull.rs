// Generated from the card store by `just card header`: notes go below the end marker.
//! Cracked Skull {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, look at target player's hand. You may choose a nonland card from it. That
//! player discards that card.
//! When enchanted creature is dealt damage, destroy it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::CrackedSkull
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::ENTERS)
            .target(&const { TargetSpec::player() })
            .effect(&sequence(&[
                look_at(you(), hand_of(&target_player())),
                may_choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), nonland()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                discard_cards(those()),
            ])),
        Ability::triggered(&Trigger::is_dealt_damage(Subject::AttachedTo, false))
            .effect(&destroy(Objects::TriggeredOn)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
