// Generated from the card store by `just card header`: notes go below the end marker.
//! Scarwood Hag {1}{G}
//! Creature — Hag, 1/1
//!
//! {G}{G}{G}{G}, {T}: Target creature gains forestwalk until end of turn. (It can't be blocked as
//! long as defending player controls a Forest.)
//! {T}: Target creature loses forestwalk until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScarwoodHag
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}{G}{G}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FORESTWALK)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::LoseKeywords(Keywords::FORESTWALK)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
