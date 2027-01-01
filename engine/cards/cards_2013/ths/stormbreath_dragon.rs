// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormbreath Dragon {3}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying, haste, protection from white
//! {5}{R}{R}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and
//! it becomes monstrous.)
//! When this creature becomes monstrous, it deals damage to each opponent equal to the number of
//! cards in that player's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormbreathDragon
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE,
            ))],
        }),
        Ability::activated(Cost::mana(mana("{5}{R}{R}"))).effect(&monstrosity(3)),
        Ability::triggered(&Trigger::BECOMES_MONSTROUS)
            .recipient_first()
            .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
                from: this(),
                parts: &[(
                    Recipients::Players(each_opponent()),
                    Amount::Count(&hand_of(&Players::ThatPlayer)),
                )],
            })),
    ])
    .card();
