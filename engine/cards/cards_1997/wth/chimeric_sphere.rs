// Generated from the card store by `just card header`: notes go below the end marker.
//! Chimeric Sphere {3}
//! Artifact
//!
//! {2}: Until end of turn, this artifact becomes a 2/1 Construct artifact creature with flying.
//! {2}: Until end of turn, this artifact becomes a 3/2 Construct artifact creature and loses
//! flying.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChimericSphere
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(1)),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Construct),
            ],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(2)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Construct),
                Modification::LoseKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
