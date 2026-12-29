// Generated from the card store by `just card header`: notes go below the end marker.
//! Istvan, Butcher of Eln {1}{B}{B}{B}
//! Legendary Creature — Human, 1/3
//!
//! Istvan attacks each combat if able.
//! Prevent all damage that would be dealt to Istvan by creatures.
//! Whenever a creature an opponent controls dies, put two +1/+1 counters on Istvan.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::IstvanButcherOfEln
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::Types(Types::CREATURE),
                to: Some(Recipients::Permanents(Objects::This)),
                combat: None,
            }),
            rewrite: Rewrite::PreventAll,
        }),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 2)),
    ])
    .card();
