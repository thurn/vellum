// Generated from the card store by `just card header`: notes go below the end marker.
//! Greenbelt Guardian {1}{G}
//! Creature — Elf Ranger, 2/2
//!
//! {G}: Target creature gains trample until end of turn.
//! Exhaust — {3}{G}: Put three +1/+1 counters on this creature. (Activate each exhaust ability only
//! once.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreenbeltGuardian
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{3}{G}")))
            .exhaust()
            .effect(&add_counters(this(), CounterKind::PlusOne, 3)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
