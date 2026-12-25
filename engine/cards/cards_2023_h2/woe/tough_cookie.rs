// Generated from the card store by `just card header`: notes go below the end marker.
//! Tough Cookie {1}{G}
//! Artifact Creature — Food Golem, 2/2
//!
//! When this creature enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
//! {2}{G}: Until end of turn, target noncreature artifact you control becomes a 4/4 artifact
//! creature.
//! {2}, {T}, Sacrifice this creature: You gain 3 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::ToughCookie
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::activated(Cost::mana(mana("{2}{G}")))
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
            )),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .card()
    .creating(&[&FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
