// Generated from the card store by `just card header`: notes go below the end marker.
//! Persistent Constrictor {4}{B}
//! Creature — Zombie Snake, 5/3
//!
//! At the beginning of each opponent's upkeep, they lose 1 life and you put a -1/-1 counter on up
//! to one target creature they control.
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PersistentConstrictor
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Whose(&Players::ThatPlayer)]),
            ))
            .effect(&sequence(&[
                lose_life(that_player(), 1),
                add_counters(target(), CounterKind::MinusOne, 1),
            ])),
        Ability::persist(),
    ])
    .card();
