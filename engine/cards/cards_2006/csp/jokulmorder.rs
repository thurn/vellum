// Generated from the card store by `just card header`: notes go below the end marker.
//! Jokulmorder {4}{U}{U}{U}
//! Creature — Leviathan, 12/12
//!
//! Trample
//! This creature enters tapped.
//! When this creature enters, sacrifice it unless you sacrifice five lands.
//! This creature doesn't untap during your untap step.
//! Whenever you play an Island, you may untap this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::Jokulmorder
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::sacrifice_n(Filter::Types(Types::LAND), 5)]),
            ),
            if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
        ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::PlaysLand,
                Subject::A(Filter::Subtype(Subtype::Island)),
            )
            .whose(Players::You),
        )
        .effect(&may(you(), &Effect::Untap(this()))),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
