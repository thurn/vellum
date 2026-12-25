// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormcloud Djinn {4}{U}
//! Creature — Djinn, 3/3
//!
//! Flying
//! This creature can block only creatures with flying.
//! {R}{R}: This creature gets +2/+0 until end of turn and deals 1 damage to you.
// End of the generated card header.
// Provisional (unread 751fcfe1a68a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormcloudDjinn
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksOnly {
                blockers: Objects::This,
                attackers: &Filter::Keywords(Keywords::FLYING),
            },
            when: When::AsUsual,
        }),
        Ability::activated(Cost::mana(mana("{R}{R}"))).effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(2, 0)], Duration::EndOfTurn),
            deal_damage_to(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
