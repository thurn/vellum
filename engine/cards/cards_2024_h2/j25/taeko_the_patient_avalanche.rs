// Generated from the card store by `just card header`: notes go below the end marker.
//! Taeko, the Patient Avalanche {3}{U}
//! Legendary Creature — Turtle Ninja, 4/5
//!
//! Taeko enters tapped.
//! Whenever another creature you control leaves the battlefield, if it didn't die, scry 1 and put a
//! +1/+1 counter on Taeko.
//! Whenever Taeko attacks, you may pay {U/B}. When you do, target attacking creature can't be
//! blocked this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::TaekoThePatientAvalanche
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::of(
            TriggerEvent::LeavesWithoutDying,
            Subject::Another(creature_you_control()),
        ))
        .effect(&sequence(&[
            scry(you(), 1),
            add_counters(this(), CounterKind::PlusOne, 1),
        ])),
        whenever_attacks(&sequence(&[
            may_pay(you(), mana("{U/B}")),
            reflexive(Condition::Did, 3),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
