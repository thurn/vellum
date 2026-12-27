// Generated from the card store by `just card header`: notes go below the end marker.
//! Polis Crusher {2}{R}{G}
//! Creature — Cyclops, 4/4
//!
//! Trample, protection from enchantments
//! {4}{R}{G}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and
//! it becomes monstrous.)
//! Whenever this creature deals combat damage to a player, if this creature is monstrous, destroy
//! target enchantment that player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PolisCrusher
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                &Filter::Types(Types::ENCHANTMENT),
            ))],
        }),
        Ability::activated(Cost::mana(mana("{4}{R}{G}"))).effect(&monstrosity(3)),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .only_if(&Condition::Monstrous(Objects::This))
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ENCHANTMENT))
                    .that_player_controls(),
            )
            .effect(&destroy(target())),
    ])
    .card();
