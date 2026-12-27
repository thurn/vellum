// Generated from the card store by `just card header`: notes go below the end marker.
//! Warden of the Wall {3}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}: Add {C}.
//! During turns other than yours, this artifact is a 2/3 Gargoyle artifact creature with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WardenOfTheWall
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Not(&Condition::TurnOf(Players::You))),
            modifications: &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(3)),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Gargoyle),
            ],
        }),
    ])
    .card();
