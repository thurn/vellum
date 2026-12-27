// Generated from the card store by `just card header`: notes go below the end marker.
//! Cyclical Evolution {3}{G}{G}
//! Sorcery
//!
//! Target creature gets +3/+3 until end of turn. Exile Cyclical Evolution with three time counters
//! on it.
//! Suspend 3—{2}{G} (Rather than cast this card from your hand, you may pay {2}{G} and exile it
//! with three time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CyclicalEvolution
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(3, 3)],
                    Duration::EndOfTurn,
                ),
                exile(this()),
                add_counters(those(), CounterKind::Time, 3),
            ])),
        Ability::suspend(3, mana("{2}{G}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
