// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrensteppe Siege {2}{W}{B}
//! Enchantment
//!
//! As this enchantment enters, choose Abzan or Mardu.
//! • Abzan — At the beginning of your end step, put a +1/+1 counter on each creature you control.
//! • Mardu — At the beginning of your end step, if a creature died under your control this turn,
//! each opponent sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const A_CREATURE_OF_YOURS_DIED: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::CreaturesDied, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::BarrensteppeSiege
    .anchors(&["Abzan", "Mardu"])
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Anchor)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&add_counters(
                permanents(creature_you_control()),
                CounterKind::PlusOne,
                1,
            ))
            .anchored(0),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&sacrifice_chosen(each_opponent(), creature(), 1))
            .only_if(&A_CREATURE_OF_YOURS_DIED)
            .anchored(1),
    ])
    .card();
