// Generated from the card store by `just card header`: notes go below the end marker.
//! Orochi Merge-Keeper {1}{G}
//! Creature — Snake Druid, 1/1
//!
//! {T}: Add {G}.
//! As long as this creature is modified, it has "{T}: Add {G}{G}." (Equipment, Auras you control,
//! and counters are modifications.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrochiMergeKeeper
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(this(), Filter::Modified)),
            modifications: &[Modification::grant(0)],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .grants(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Green, 2))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
