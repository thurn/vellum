// Generated from the card store by `just card header`: notes go below the end marker.
//! Heart-Piercer Bow {2}
//! Artifact — Equipment
//!
//! Whenever equipped creature attacks, this Equipment deals 1 damage to target creature defending
//! player controls.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 8f8d6208cb87, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartPiercerBow
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(1),
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
