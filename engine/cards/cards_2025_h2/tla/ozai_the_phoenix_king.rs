// Generated from the card store by `just card header`: notes go below the end marker.
//! Ozai, the Phoenix King {2}{B}{B}{R}{R}
//! Legendary Creature — Human Noble, 7/7
//!
//! Trample, firebending 4, haste
//! If you would lose unspent mana, that mana becomes red instead.
//! Ozai has flying and indestructible as long as you have six or more unspent mana.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OzaiThePhoenixKing
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        firebending(4),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::unspent_mana_becomes(ManaColor::Red)),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::UnspentMana(Players::You),
                Comparison::AtLeast,
                Amount::Fixed(6),
            )),
            modifications: &[Modification::AddKeywords(
                Keywords::FLYING.union(Keywords::INDESTRUCTIBLE),
            )],
        }),
    ])
    .card();
