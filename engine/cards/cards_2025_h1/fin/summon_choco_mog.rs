// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: Choco/Mog {2}{W}
//! Enchantment Creature — Saga Bird Moogle, 3/3
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I, II, III, IV — Stampede! — Other creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SummonChocoMog
    .abilities(&[Ability::chapters::<1, 4>().effect(&modify(
        Objects::Other(&permanents(creature_you_control())),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Stampede!")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
