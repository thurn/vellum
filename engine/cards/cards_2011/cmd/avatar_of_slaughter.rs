// Generated from the card store by `just card header`: notes go below the end marker.
//! Avatar of Slaughter {6}{R}{R}
//! Creature — Avatar, 8/8
//!
//! All creatures have double strike and attack each combat if able.
// End of the generated card header.
// Provisional (unread ed304db47a19, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvatarOfSlaughter
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::CREATURE)),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(permanents(Filter::Types(Types::CREATURE))),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .card();
