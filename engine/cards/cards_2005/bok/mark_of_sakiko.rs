// Generated from the card store by `just card header`: notes go below the end marker.
//! Mark of Sakiko {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "Whenever this creature deals combat damage to a player, add that much
//! {G}. Until end of turn, you don't lose this mana as steps and phases end."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarkOfSakiko
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Mana(
            ManaGain::Kept {
                player: Players::You,
                color: ManaColor::Green,
                amount: Amount::Carried,
                until: Duration::EndOfTurn,
            },
        )),
    ])
    .card();
