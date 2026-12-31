// Generated from the card store by `just card header`: notes go below the end marker.
//! Yorvo, Lord of Garenbrig {G}{G}{G}
//! Legendary Creature — Giant Noble, 0/0
//!
//! Yorvo enters with four +1/+1 counters on it.
//! Whenever another green creature you control enters, put a +1/+1 counter on Yorvo. Then if that
//! creature's power is greater than Yorvo's power, put another +1/+1 counter on Yorvo.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Colors(Colors::GREEN),
    ])),
);

pub static CARD: CardDef = Printed::YorvoLordOfGarenbrig
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(4),
        )),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            if_then(
                Condition::Compare(
                    Amount::Power(Objects::TriggeredOn),
                    Comparison::MoreThan,
                    Amount::Power(Objects::This),
                ),
                &add_counters(this(), CounterKind::PlusOne, 1),
            ),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).joined(&[Join::StopThen]).refers(&[
            (1, Reference::That(ReferenceNoun::Creature)),
            (3, Reference::Name),
        ]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Yorvo takes two counters for a larger commander cast from the command zone",
    )
    .interaction(&[Card::AggressiveMammoth])
    .at(1, P0, TurnStep::PrecombatMain)
    .format(GameFormat::Commander)
    .battlefield(
        P0,
        &[
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
        ],
    )
    .hand(P0, &[Card::YorvoLordOfGarenbrig])
    .command_zone(P0, &[Card::AggressiveMammoth])
    .command_zone(P1, &[Prop::Vanilla])
    .actions(&[
        Action::cast(P0, Card::YorvoLordOfGarenbrig),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::cast(P0, Card::AggressiveMammoth),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::assert(Assertion::Counters {
            player: P0,
            card: Card::YorvoLordOfGarenbrig,
            kind: CounterKind::PlusOne,
            count: 6,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::AggressiveMammoth,
            count: 1,
        }),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
    ])];
}
