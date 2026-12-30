// Generated from the card store by `just card header`: notes go below the end marker.
//! Andradite Leech {2}{B}
//! Creature — Leech, 2/2
//!
//! Black spells you cast cost {B} more to cast.
//! {B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AndraditeLeech
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Colors(Colors::BLACK),
            SpellCost::MoreColoredMana(&mana("{B}")),
        )),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
