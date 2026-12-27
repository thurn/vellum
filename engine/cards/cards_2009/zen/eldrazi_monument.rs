// Generated from the card store by `just card header`: notes go below the end marker.
//! Eldrazi Monument {5}
//! Artifact
//!
//! Creatures you control get +1/+1 and have flying and indestructible.
//! At the beginning of your upkeep, sacrifice a creature. If you can't, sacrifice this artifact.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EldraziMonument
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::INDESTRUCTIBLE)),
            ],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1),
            if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
