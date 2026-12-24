// Generated from the card store by `just card header`: notes go below the end marker.
//! Inventive Wingsmith {2}{W}
//! Creature — Dwarf Artificer, 2/4
//!
//! At the beginning of your end step, if you haven't cast a spell from your hand this turn and this
//! creature doesn't have a flying counter on it, put a flying counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If you haven't cast a spell from your hand this turn".
const NONE_FROM_HAND: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::SpellsCastFromHand, Span::ThisTurn),
    Comparison::Equal,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::InventiveWingsmith
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::All(&[
                NONE_FROM_HAND,
                Condition::Not(&Condition::Is(
                    Objects::This,
                    Filter::WithCounter(Some(CounterKind::Flying)),
                )),
            ]))
            .effect(&add_counters(this(), CounterKind::Flying, 1)),
    ])
    .card();
