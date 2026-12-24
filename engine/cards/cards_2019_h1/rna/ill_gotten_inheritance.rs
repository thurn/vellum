// Generated from the card store by `just card header`: notes go below the end marker.
//! Ill-Gotten Inheritance {3}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, this enchantment deals 1 damage to each opponent and you gain 1
//! life.
//! {5}{B}, Sacrifice this enchantment: It deals 4 damage to target opponent and you gain 4 life.
// End of the generated card header.
// Provisional (unread 1d337d7b769e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllGottenInheritance
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
            gain_life(you(), 1),
        ])),
        Ability::activated(Cost::of(mana("{5}{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                deal_damage_to(target_player(), 4),
                gain_life(you(), 4),
            ])),
    ])
    .card();
