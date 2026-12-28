// Generated from the card store by `just card header`: notes go below the end marker.
//! U.S.S. Defiant, Mirror Migrant {2}
//! Legendary Artifact — Spacecraft, 5/5
//!
//! Flash
//! When U.S.S. Defiant enters, it and up to one target creature you control phase out. (Treat them
//! and anything attached to them as though they don't exist until your next turn.)
//! Station
//! 8+ | Flying
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::USSDefiantMirrorMigrant
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&phase_out(Objects::And(&this(), &target()))),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<8>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
