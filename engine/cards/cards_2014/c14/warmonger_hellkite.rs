// Generated from the card store by `just card header`: notes go below the end marker.
//! Warmonger Hellkite {4}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying
//! All creatures attack each combat if able.
//! {1}{R}: Attacking creatures get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread aca070d70d77, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarmongerHellkite
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(permanents(Filter::Types(Types::CREATURE))),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
