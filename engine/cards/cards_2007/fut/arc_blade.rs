// Generated from the card store by `just card header`: notes go below the end marker.
//! Arc Blade {3}{R}{R}
//! Sorcery
//!
//! Arc Blade deals 2 damage to any target. Exile Arc Blade with three time counters on it.
//! Suspend 3—{2}{R} (Rather than cast this card from your hand, you may pay {2}{R} and exile it
//! with three time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcBlade
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                deal_damage_to_any_target(2),
                exile(this()),
                add_counters(those(), CounterKind::Time, 3),
            ])),
        Ability::suspend(3, mana("{2}{R}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
