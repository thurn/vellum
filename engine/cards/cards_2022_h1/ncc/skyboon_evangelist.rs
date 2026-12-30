// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyboon Evangelist {4}{W}
//! Creature — Bird Advisor, 3/3
//!
//! Flying
//! When this creature enters, support 6. (Put a +1/+1 counter on each of up to six other target
//! creatures.)
//! Whenever a creature with a counter on it attacks one of your opponents, that creature gains
//! flying until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        with_any_counter(),
    ])),
);

pub static CARD: CardDef = Printed::SkyboonEvangelist
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to(6, TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .other(),
            )
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&TRIGGER_0.attacking(Players::EachOpponent)).effect(&modify(
            that_card(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EVANGELIST: &str = Card::SkyboonEvangelist;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("attacking a planeswalker is not attacking an opponent")
                .battlefield(P0, &[EVANGELIST])
                .permanents(
                    P0,
                    &[Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 1)],
                )
                .battlefield(P1, &[Prop::Planeswalker])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Prop::Vanilla),
                    ME.chooses(DecisionKind::AttackTarget, Prop::Planeswalker),
                    stack(0),
                ]),
        ];
}
