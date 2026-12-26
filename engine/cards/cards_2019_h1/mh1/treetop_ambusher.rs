// Generated from the card store by `just card header`: notes go below the end marker.
//! Treetop Ambusher {1}{G}
//! Creature — Elf Berserker, 2/1
//!
//! Dash {1}{G} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
//! Whenever this creature attacks, target creature you control gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreetopAmbusher
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
        Ability::dash(),
    ])
    .casting(&[CastingOption::Dash(mana("{1}{G}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
