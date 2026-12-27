// Generated from the card store by `just card header`: notes go below the end marker.
//! Hundred-Handed One {2}{W}{W}
//! Creature — Giant, 3/5
//!
//! Vigilance
//! {3}{W}{W}{W}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it
//! and it becomes monstrous.)
//! As long as this creature is monstrous, it has reach and can block an additional ninety-nine
//! creatures each combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HundredHandedOne
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{W}{W}{W}"))).effect(&monstrosity(3)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Monstrous(Objects::This)),
            modifications: &[Modification::AddKeywords(Keywords::REACH)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlockAdditional(Objects::This, 99),
            when: When::AsUsual,
        })
        .only_if(&Condition::Monstrous(Objects::This)),
    ])
    .card();
