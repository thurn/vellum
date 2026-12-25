// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawn of a New Age {1}{W}
//! Enchantment
//!
//! This enchantment enters with a hope counter on it for each creature you control.
//! At the beginning of your end step, remove a hope counter from this enchantment. If you do, draw
//! a card. Then if this enchantment has no hope counters on it, sacrifice it and you gain 4 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::DawnOfANewAge
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Hope,
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            remove_counters(this(), CounterKind::Hope, 1),
            if_then(if_you_do(), &draw(you(), 1)),
            if_then(
                Condition::Compare(
                    Amount::Counters(this(), CounterKind::Hope),
                    Comparison::AtMost,
                    Amount::Fixed(0),
                ),
                &sequence(&[sacrifice(this()), gain_life(you(), 4)]),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
