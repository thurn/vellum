// Generated from the card store by `just card header`: notes go below the end marker.
//! Forgestoker Dragon {4}{R}{R}
//! Creature — Dragon, 5/4
//!
//! Flying
//! {1}{R}: This creature deals 1 damage to target creature. That creature can't block this combat.
//! Activate only if this creature is attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "That creature can't block this combat."
static CANT_BLOCK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Block(target()),
    when: When::Never,
};

pub static CARD: CardDef = Printed::ForgestokerDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{R}")))
        .only_if(&Condition::Is(this(), Filter::Attacking))
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
            change_rule(&CANT_BLOCK, Duration::EndOfCombat),
        ]))])
    .card();
