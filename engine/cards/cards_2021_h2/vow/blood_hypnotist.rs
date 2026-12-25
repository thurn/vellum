// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Hypnotist {2}{R}
//! Creature — Vampire, 3/3
//!
//! This creature can't block.
//! Whenever you sacrifice one or more Blood tokens, target creature can't block this turn. This
//! ability triggers only once each turn.
// End of the generated card header.
// Provisional (unread 627d2c1584aa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::sacrifices(
    Players::You,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Blood),
        Filter::Token,
    ])),
)
.batched();

pub static CARD: CardDef = Printed::BloodHypnotist
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&TRIGGER_0)
            .triggers_once_each_turn()
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
