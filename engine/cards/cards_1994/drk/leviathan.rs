// Generated from the card store by `just card header`: notes go below the end marker.
//! Leviathan {5}{U}{U}{U}{U}
//! Creature — Leviathan, 10/10
//!
//! Trample
//! This creature enters tapped and doesn't untap during your untap step.
//! At the beginning of your upkeep, you may sacrifice two Islands. If you do, untap this creature.
//! This creature can't attack unless you sacrifice two Islands. (This cost is paid as attackers are
//! declared.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Leviathan
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::sacrifice_n(Filter::Subtype(Subtype::Island), 2)]),
            ),
            if_then(if_you_do(), &Effect::Untap(this())),
        ])),
        Ability::rule_change(
            &const {
                RuleChange {
                    players: Players::You,
                    when: When::AsUsual,
                    what: Governed::AttackCostPart {
                        creatures: Objects::This,
                        cost: &CostPart::sacrifice_n(Filter::Subtype(Subtype::Island), 2),
                    },
                }
            },
        ),
    ])
    .card();
