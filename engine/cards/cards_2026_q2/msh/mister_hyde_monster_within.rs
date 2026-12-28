// Generated from the card store by `just card header`: notes go below the end marker.
//! Mister Hyde, Monster Within {2}{G}
//! Legendary Creature — Human Villain, 2/2
//!
//! At the beginning of your upkeep, choose one —
//! • Put a +1/+1 counter on Mister Hyde.
//! • Remove a counter from a creature you control. If you do, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COUNTERED: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    with_any_counter(),
]));

pub static CARD: CardDef = Printed::MisterHydeMonsterWithin
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).choosing(
            &Modal::choose_one(&[
                Mode::new(&add_counters(this(), CounterKind::PlusOne, 1), &[]),
                Mode::new(
                    &sequence(&[
                        choose(you(), COUNTERED, Prompt::new(Purpose::Choose).most(1)),
                        remove_any_counters(those(), 1),
                        if_then(Condition::Did, &draw(you(), 1)),
                    ]),
                    &[],
                ),
            ]),
        ),
    ])
    .card();
