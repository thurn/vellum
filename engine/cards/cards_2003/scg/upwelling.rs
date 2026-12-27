// Generated from the card store by `just card header`: notes go below the end marker.
//! Upwelling {3}{G}
//! Enchantment
//!
//! Players don't lose unspent mana as steps and phases end.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const KEPT: PlayerRules = PlayerRules::keeps_unspent_mana(ManaColor::White)
    .union(PlayerRules::keeps_unspent_mana(ManaColor::Blue))
    .union(PlayerRules::keeps_unspent_mana(ManaColor::Black))
    .union(PlayerRules::keeps_unspent_mana(ManaColor::Red))
    .union(PlayerRules::keeps_unspent_mana(ManaColor::Green))
    .union(PlayerRules::keeps_unspent_mana(ManaColor::Colorless));

pub static CARD: CardDef = Printed::Upwelling
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::Player(KEPT),
        when: When::AsUsual,
    })])
    .card();
