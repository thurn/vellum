// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos the Defiler {2}{B}{B}{R}{R}
//! Legendary Creature — Demon, 7/6
//!
//! Flying, trample
//! Whenever Rakdos attacks, sacrifice half the non-Demon permanents you control, rounded up.
//! Whenever Rakdos deals combat damage to a player, that player sacrifices half the non-Demon
//! permanents they control of their choice, rounded up.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NON_DEMON: Filter = Filter::Not(&Filter::Subtype(Subtype::Demon));
static YOURS: Amount = Amount::Count(&permanents_controlled_by(&Players::You, NON_DEMON));
static THEIRS: Amount = Amount::Count(&permanents_controlled_by(&Players::ThatPlayer, NON_DEMON));

pub static CARD: CardDef = Printed::RakdosTheDefiler
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&sacrifice_half(
            you(),
            NON_DEMON,
            &YOURS,
            true,
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sacrifice_half(
            that_player(),
            NON_DEMON,
            &THEIRS,
            true,
        )),
    ])
    .card();
