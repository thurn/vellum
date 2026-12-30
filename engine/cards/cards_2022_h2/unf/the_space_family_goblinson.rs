// Generated from the card store by `just card header`: notes go below the end marker.
//! The Space Family Goblinson {2}{R}{G}
//! Legendary Creature — Goblin Guest, 1/1
//!
//! The Space Family Goblinson has trample as long as you've rolled three or more dice this turn.
//! Whenever you roll a die, put a +1/+1 counter on The Space Family Goblinson.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You've rolled three or more dice this turn".
const ROLLED_THREE_DICE: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::DiceRolled, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::TheSpaceFamilyGoblinson
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(ROLLED_THREE_DICE),
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::triggered(&Trigger::rolls_die(Players::You)).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
