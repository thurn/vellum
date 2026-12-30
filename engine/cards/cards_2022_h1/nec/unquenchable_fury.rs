// Generated from the card store by `just card header`: notes go below the end marker.
//! Unquenchable Fury {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "Whenever this creature attacks, it deals X damage to defending player,
//! where X is the number of cards in their hand."
//! When this Aura is put into your graveyard from the battlefield, return it to your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnquenchableFury
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(
            &const { Trigger::put_into_graveyard(Players::You, Some(Zone::Battlefield)) },
        )
        .effect(&return_to_hand(that_card())),
    ])
    .grants(&[Ability::triggered(&Trigger::ATTACKS)
        .effect(&Effect::DealDamage {
            to: Recipients::Players(Players::DefendingPlayer),
            amount: Amount::Count(&hand_of(&Players::DefendingPlayer)),
        })
        .where_x()])
    .card();
