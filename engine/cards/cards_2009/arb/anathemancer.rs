// Generated from the card store by `just card header`: notes go below the end marker.
//! Anathemancer {1}{B}{R}
//! Creature — Zombie Wizard, 2/2
//!
//! When this creature enters, it deals damage to target player equal to the number of nonbasic
//! lands that player controls.
//! Unearth {5}{B}{R} ({5}{B}{R}: Return this card from your graveyard to the battlefield. It gains
//! haste. Exile it at the beginning of the next end step or if it would leave the battlefield.
//! Unearth only as a sorcery.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Anathemancer
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Count(&permanents_controlled_by(&target_player(), nonbasic_land())),
            }),
        Ability::unearth(mana("{5}{B}{R}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
