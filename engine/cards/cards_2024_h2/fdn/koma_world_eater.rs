// Generated from the card store by `just card header`: notes go below the end marker.
//! Koma, World-Eater {3}{G}{G}{U}{U}
//! Legendary Creature — Serpent, 8/12
//!
//! This spell can't be countered.
//! Trample, ward {4}
//! Whenever Koma deals combat damage to a player, create four 3/3 blue Serpent creature tokens
//! named Koma's Coil.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Koma, World-Eater
static KOMA_S_COIL: CardDef = Token::KomasCoil.card();

pub static CARD: CardDef = Printed::KomaWorldEater
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::ward(Cost::mana(mana("{4}"))),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&create_tokens(
            you(),
            &KOMA_S_COIL,
            4,
        )),
    ])
    .card()
    .creating(&[&KOMA_S_COIL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
