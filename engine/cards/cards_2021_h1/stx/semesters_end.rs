// Generated from the card store by `just card header`: notes go below the end marker.
//! Semester's End {3}{W}
//! Instant
//!
//! Exile any number of target creatures and/or planeswalkers you control. At the beginning of the
//! next end step, return each of them to the battlefield under its owner's control. Each of them
//! enters with an additional +1/+1 counter on it if it's a creature and an additional loyalty
//! counter on it if it's a planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static RETURNED: PutOnto = PutOnto {
    counters: &[
        (CounterKind::PlusOne, Amount::Fixed(1)),
        (CounterKind::Loyalty, Amount::Fixed(1)),
    ],
    ..onto_battlefield(carried_object())
};

pub static CARD: CardDef = Printed::SemestersEnd
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                    yours(),
                ]),
            ))
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &Effect::Bring(Bring::ReturnCountedByType {
                put: &RETURNED,
                only: &[
                    (CounterKind::PlusOne, Types::CREATURE),
                    (CounterKind::Loyalty, Types::PLANESWALKER),
                ],
            }),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "The creature returns with a +1/+1 counter and the planeswalker with a loyalty",
    )
    .hand(P0, &[Card::SemestersEnd])
    .battlefield(
        P0,
        &[
            Prop::Vanilla,
            Prop::Planeswalker,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
        ],
    )
    .actions(&[
        ME.casts(Card::SemestersEnd),
        ME.target_count(2),
        ME.targets(Prop::Vanilla),
        Resolve,
        ME.has_cards(Zone::Exile, 2),
        advance_to(1, TurnStep::End),
        Resolve,
        ME.pt(Prop::Vanilla, 3, 2),
        ME.counters(Prop::Vanilla, CounterKind::Loyalty, 0),
        ME.has_loyalty(Prop::Planeswalker, 4),
        ME.counters(Prop::Planeswalker, CounterKind::PlusOne, 0),
    ])];
}
