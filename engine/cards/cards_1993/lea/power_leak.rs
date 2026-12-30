// Generated from the card store by `just card header`: notes go below the end marker.
//! Power Leak {1}{U}
//! Enchantment — Aura
//!
//! Enchant enchantment
//! At the beginning of the upkeep of enchanted enchantment's controller, that player may pay any
//! amount of mana. This Aura deals 2 damage to that player. Prevent X of that damage, where X is
//! the amount of mana that player paid this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PowerLeak
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT))),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::ControllerOf(Objects::AttachedTo),
        ))
        .effect(&sequence(&[
            may_pay(that_player(), mana("{X}")),
            prevent_damage(
                Recipients::Players(that_player()),
                Prevention::OfThisDamage(&Amount::X),
                None,
                PreventSide::To,
                false,
            ),
            deal_damage_to(that_player(), 2),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
