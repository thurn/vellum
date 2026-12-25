// Generated from the card store by `just card header`: notes go below the end marker.
//! Alloy Animist {G}
//! Creature — Human Druid, 1/1
//!
//! {2}{G}: Until end of turn, target noncreature artifact you control becomes a 4/4 artifact
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlloyAnimist
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Not(&Filter::Types(Types::CREATURE)),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
