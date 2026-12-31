// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloak of Confusion {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! Whenever enchanted creature attacks and isn't blocked, you may have it assign no combat damage
//! this turn. If you do, defending player discards a card at random.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloakOfConfusion
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::AttacksAndIsntBlocked,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&may(
            you(),
            &sequence(&[
                change_rule(
                    &assigns_combat_damage(Objects::AttachedTo, Assigns::Nothing),
                    Duration::EndOfTurn,
                ),
                discard_at_random(defending_player(), Amount::Fixed(1)),
            ]),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
