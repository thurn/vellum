// Generated from the card store by `just card header`: notes go below the end marker.
//! War Tax {2}{U}
//! Enchantment
//!
//! {X}{U}: This turn, creatures can't attack unless their controller pays {X} for each attacking
//! creature they control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarTax
    .abilities(&[
        Ability::activated(Cost::mana(mana("{X}{U}"))).effect(&change_rule(
            &RuleChange {
                players: Players::EachPlayer,
                what: Governed::AttackCostAnywhereBy(&Amount::X),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();
