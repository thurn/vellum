// Generated from the card store by `just card header`: notes go below the end marker.
//! Errant, Street Artist {U}
//! Legendary Creature — Human Rogue, 0/3
//!
//! Flash
//! Defender, haste
//! {1}{U}, {T}: Copy target spell you control that wasn't cast. You may choose new targets for the
//! copy.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ErrantStreetArtist
    .keywords(
        Keywords::DEFENDER
            .union(Keywords::FLASH)
            .union(Keywords::HASTE),
    )
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::All(&[yours(), Filter::Not(&Filter::WasCast)]),
            ))
            .effect(&copy_spell(target())),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
