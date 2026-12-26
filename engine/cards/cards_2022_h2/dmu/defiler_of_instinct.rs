// Generated from the card store by `just card header`: notes go below the end marker.
//! Defiler of Instinct {2}{R}{R}
//! Creature — Phyrexian Kavu, 4/4
//!
//! First strike
//! As an additional cost to cast red permanent spells, you may pay 2 life. Those spells cost {R}
//! less to cast if you paid life this way. This effect reduces only the amount of red mana you pay.
//! Whenever you cast a red permanent spell, this creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RED_PERMANENT: Filter =
    Filter::All(&[Filter::Colors(Colors::RED), Filter::Types(Types::PERMANENT)]);

pub static CARD: CardDef = Printed::DefilerOfInstinct
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::LifeForLess {
                spells: RED_PERMANENT,
                color: ManaColor::Red,
            },
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::casts(Players::You, RED_PERMANENT))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
