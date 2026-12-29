// Generated from the card store by `just card header`: notes go below the end marker.
//! Suspended Sentence {3}{B}
//! Instant
//!
//! Destroy target creature an opponent controls. That player loses 3 life. Exile Suspended Sentence
//! with three time counters on it.
//! Suspend 3—{1}{B} (Rather than cast this card from your hand, you may pay {1}{B} and exile it
//! with three time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuspendedSentence
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&sequence(&[
                destroy(target()),
                lose_life(Players::ControllerOf(target()), 3),
                exile(this()),
                add_counters(those(), CounterKind::Time, 3),
            ])),
        Ability::suspend(3, mana("{1}{B}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
