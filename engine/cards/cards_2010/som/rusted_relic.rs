// Generated from the card store by `just card header`: notes go below the end marker.
//! Rusted Relic {4}
//! Artifact
//!
//! Metalcraft — This artifact is a 5/5 Golem artifact creature as long as you control three or more
//! artifacts.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You control three or more artifacts".
const METALCRAFT: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        yours(),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(3),
);
pub static CARD: CardDef = Printed::RustedRelic
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(METALCRAFT),
        modifications: &[
            Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
            Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
            Modification::SetSubtype(Subtype::Golem),
        ],
    })])
    .flavor_words(&[FlavorWord::new(0, "Metalcraft")])
    .card();
