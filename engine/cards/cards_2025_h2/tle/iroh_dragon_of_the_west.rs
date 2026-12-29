// Generated from the card store by `just card header`: notes go below the end marker.
//! Iroh, Dragon of the West {2}{R}{R}
//! Legendary Creature — Human Noble Ally, 4/4
//!
//! Haste
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
//! At the beginning of combat on your turn, each creature you control with a counter on it gains
//! firebending 2 until end of turn. (Whenever it attacks, add {R}{R}. This mana lasts until end of
//! combat.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IrohDragonOfTheWest
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::mentor(),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    with_any_counter(),
                ])),
                &[Modification::grant(0)],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .grants(&[firebending(2)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const IROH: &str = Card::IrohDragonOfTheWest;
    const BEAR: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("creature with two counter kinds gains firebending 2 once")
            .permanents(
                P0,
                &[
                    Permanent::new(IROH),
                    Permanent::new(BEAR)
                        .counters(CounterKind::PlusOne, 1)
                        .counters(CounterKind::Charge, 1),
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.passes(),
                ME.attacks_with(BEAR),
                ME.done_attacking(),
                advance_to(1, TurnStep::DeclareAttackers),
                stack(1),
                Resolve,
                ME.mana(ManaColor::Red, 2),
            ]),
        Scenario::new("creature without counters gains no firebending")
            .battlefield(P0, &[IROH, BEAR])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.passes(),
                ME.attacks_with(BEAR),
                ME.done_attacking(),
                advance_to(1, TurnStep::DeclareAttackers),
                stack(0),
                ME.mana(ManaColor::Red, 0),
            ]),
        Scenario::new("mentor puts a +1/+1 counter on a smaller attacking creature")
            .battlefield(P0, &[IROH, BEAR])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                Resolve,
                ME.passes(),
                ME.attacks_with(IROH),
                ME.attacks_with(BEAR),
                advance_to(1, TurnStep::DeclareAttackers),
                Resolve,
                ME.counters(BEAR, CounterKind::PlusOne, 1),
                ME.pt(BEAR, 3, 3),
            ]),
    ];
}
