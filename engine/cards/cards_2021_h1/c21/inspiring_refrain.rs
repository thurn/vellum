// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspiring Refrain {4}{U}{U}
//! Sorcery
//!
//! Draw two cards. Exile Inspiring Refrain with three time counters on it.
//! Suspend 3—{2}{U} (Rather than cast this card from your hand, you may pay {2}{U} and exile it
//! with three time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InspiringRefrain
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::Fixed(2),
            },
            exile(this()),
            add_counters(those(), CounterKind::Time, 3),
        ])),
        Ability::suspend(3, mana("{2}{U}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
