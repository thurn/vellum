// Generated from the card store by `just card header`: notes go below the end marker.
//! Festering March {3}{B}{B}
//! Sorcery
//!
//! Creatures your opponents control get -1/-1 until end of turn. Exile Festering March with three
//! time counters on it.
//! Suspend 3—{2}{B} (Rather than cast this card from your hand, you may pay {2}{B} and exile it
//! with three time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FesteringMarch
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ])),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
            exile(this()),
            add_counters(those(), CounterKind::Time, 3),
        ])),
        Ability::suspend(3, mana("{2}{B}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
