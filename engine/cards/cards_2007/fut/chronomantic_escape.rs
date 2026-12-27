// Generated from the card store by `just card header`: notes go below the end marker.
//! Chronomantic Escape {4}{W}{W}
//! Sorcery
//!
//! Until your next turn, creatures can't attack you. Exile Chronomantic Escape with three time
//! counters on it.
//! Suspend 3—{2}{W} (Rather than cast this card from your hand, you may pay {2}{W} and exile it
//! with three time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChronomanticEscape
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::PlayerBeAttacked,
                    when: When::Never,
                },
                Duration::UntilYourNextTurn,
            ),
            exile(this()),
            add_counters(those(), CounterKind::Time, 3),
        ])),
        Ability::suspend(3, mana("{2}{W}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
