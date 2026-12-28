// Generated from the card store by `just card header`: notes go below the end marker.
//! Chimeric Coils {1}
//! Artifact
//!
//! {X}{1}: This artifact becomes an X/X Construct artifact creature. Sacrifice it at the beginning
//! of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChimericCoils
    .abilities(&[
        Ability::activated(Cost::mana(mana("{X}{1}"))).effect(&sequence(&[
            modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::X, &Amount::X),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                    Modification::SetSubtype(Subtype::Construct),
                ],
                Duration::Indefinite,
            ),
            delay_with(1, this()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
