// Generated from the card store by `just card header`: notes go below the end marker.
//! Nine Lives {1}{W}{W}
//! Enchantment
//!
//! Hexproof
//! If a source would deal damage to you, prevent that damage and put an incarnation counter on this
//! enchantment.
//! When there are nine or more incarnation counters on this enchantment, exile it.
//! When this enchantment leaves the battlefield, you lose the game.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NineLives
    .keywords(Keywords::HEXPROOF)
    .abilities(&[
        Ability::replacing(&Replacement::prevents_damage_for_a_counter(
            you(),
            CounterKind::Incarnation,
        )),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Counters(Objects::This, CounterKind::Incarnation),
            Comparison::AtLeast,
            Amount::Fixed(9),
        )))
        .effect(&exile(this())),
        Ability::triggered(&Trigger::LEAVES).effect(&lose_game(you())),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(1, Reference::It)]),
        Wording::of(2).says_you(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Two attackers put an incarnation counter each on Nine Lives")
            .battlefield(P0, &[Card::NineLives])
            .battlefield(P1, &[Prop::Vanilla, Prop::Vanilla])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                THEM.attacks_with(Prop::Vanilla),
                advance_to(2, TurnStep::EndOfCombat),
                ME.life(20),
                ME.counters(Card::NineLives, CounterKind::Incarnation, 2),
            ]),
        Scenario::new("The ninth incarnation counter exiles Nine Lives and its controller loses")
            .permanents(
                P0,
                &[Permanent::new(Card::NineLives).counters(CounterKind::Incarnation, 8)],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                advance_to(2, TurnStep::CombatDamage),
                stack(1),
                Resolve,
                ME.has(Zone::Exile, Card::NineLives, 1),
                stack(1),
                Resolve,
                wins(THEM),
            ]),
    ];
}
