// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning, Army of One {1}{R}{W}
//! Legendary Creature — Human Soldier, 3/2
//!
//! First strike, trample, lifelink
//! Stagger — Whenever Lightning deals combat damage to a player, until your next turn, if a source
//! would deal damage to that player or a permanent that player controls, it deals double that
//! damage instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Damage to that player or a permanent that player controls."
static TO_THEM: DamageMatch = DamageMatch {
    to: Some(Recipients::Both(
        Players::ThatPlayer,
        permanents(Filter::Whose(&Players::ThatPlayer)),
    )),
    ..DamageMatch::ANY
};

pub static CARD: CardDef = Printed::LightningArmyOfOne
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::LIFELINK)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &Effect::ReplaceDamage {
                matching: &TO_THEM,
                rewrite: Rewrite::Multiply(2),
                duration: Duration::UntilYourNextTurn,
            },
        ),
    ])
    .flavor_words(&[FlavorWord::new(0, "Stagger")])
    .card();
