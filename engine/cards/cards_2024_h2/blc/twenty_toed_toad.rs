// Generated from the card store by `just card header`: notes go below the end marker.
//! Twenty-Toed Toad {3}{U}
//! Creature — Frog Wizard, 3/3
//!
//! Your maximum hand size is twenty.
//! Whenever you attack with two or more creatures, put a +1/+1 counter on this creature and draw a
//! card.
//! Whenever this creature attacks, you win the game if there are twenty or more counters on it or
//! you have twenty or more cards in hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "you win the game if there are twenty or more counters on it or you have twenty or more cards
/// in hand."
static TWENTY: Effect = if_then(
    Condition::Any(&[
        Condition::Compare(
            Amount::AllCounters(&Objects::This),
            Comparison::AtLeast,
            Amount::Fixed(20),
        ),
        Condition::Compare(
            Amount::Count(&hand_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(20),
        ),
    ]),
    &win_game(you()),
);

pub static CARD: CardDef = Printed::TwentyToedToad
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MaximumHandSize(HandSize::Set(20)),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            creature(),
            Declared::at_least(2),
        ))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            draw(you(), 1),
        ])),
        whenever_attacks(&TWENTY),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
