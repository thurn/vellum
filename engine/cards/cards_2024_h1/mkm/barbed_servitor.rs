// Generated from the card store by `just card header`: notes go below the end marker.
//! Barbed Servitor {3}{B}
//! Artifact Creature — Construct, 1/1
//!
//! Indestructible
//! When this creature enters, suspect it. (It has menace and can't block.)
//! Whenever this creature deals combat damage to a player, you draw a card and you lose 1 life.
//! Whenever this creature is dealt damage, target opponent loses that much life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarbedServitor
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        when_enters(&Effect::Keyword(&KeywordEffect::Designation(
            DesignationEffect::Suspect(this()),
        ))),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
            .target(&TargetSpec::opponent())
            .effect(&Effect::LoseLife {
                player: target_player(),
                amount: Amount::Carried,
            }),
    ])
    .wordings(&[Wording::of(1).says_you().joined(&[Join::And])])
    .card();
