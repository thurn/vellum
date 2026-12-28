// Generated from the card store by `just card header`: notes go below the end marker.
//! Realm-Scorcher Hellkite {4}{R}{R}
//! Creature — Dragon, 4/6
//!
//! Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
//! Flying, haste
//! When this creature enters, if it was bargained, add four mana in any combination of colors.
//! {1}{R}: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RealmScorcherHellkite
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        when_enters(&Effect::Mana(ManaGain::InAnyCombination {
            player: you(),
            amount: Amount::Fixed(4),
            colors: Colors::ALL,
        }))
        .only_if(&Condition::Paid(CastingKind::Bargain)),
        Ability::activated(Cost::mana(mana("{1}{R}")))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .casting(&[CastingOption::Bargain])
    .card();
