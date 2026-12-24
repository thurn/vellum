// Generated from the card store by `just card header`: notes go below the end marker.
//! Akoum Firebird {2}{R}{R}
//! Creature — Phoenix, 3/3
//!
//! Flying, haste
//! This creature attacks each combat if able.
//! Landfall — Whenever a land you control enters, you may pay {4}{R}{R}. If you do, return this
//! card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread df48986c8756, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AkoumFirebird
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&TRIGGER_0)
            .in_graveyard()
            .landfall()
            .effect(&sequence(&[
                may_pay(you(), mana("{4}{R}{R}")),
                if_then(if_you_do(), &return_to_battlefield(this())),
            ])),
    ])
    .card();
