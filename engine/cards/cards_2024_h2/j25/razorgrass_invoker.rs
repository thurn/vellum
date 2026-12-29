// Generated from the card store by `just card header`: notes go below the end marker.
//! Razorgrass Invoker {3}{G}
//! Creature — Elf Scout, 4/3
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! {8}: This creature and up to one other target creature each get +3/+3 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RazorgrassInvoker
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::mana(mana("{8}")))
        .target(
            &TargetSpec::one(TargetKind::Permanent, creature())
                .optional()
                .other(),
        )
        .effect(&modify(
            Objects::And(&this(), &target()),
            &[Modification::ModifyPt(3, 3)],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
