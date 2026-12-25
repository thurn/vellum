// Generated from the card store by `just card header`: notes go below the end marker.
//! Unctus, Grand Metatect {1}{U}{U}
//! Legendary Artifact Creature — Phyrexian Vedalken, 2/4
//!
//! Other blue creatures you control have "Whenever this creature becomes tapped, draw a card, then
//! discard a card."
//! Other artifact creatures you control get +1/+1.
//! {U/P}: Until end of turn, target creature you control becomes a blue artifact in addition to its
//! other colors and types. Activate only as a sorcery. ({U/P} can be paid with either {U} or 2
//! life.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnctusGrandMetatect
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::BLUE),
            ]))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{U/P}")))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::AddColors(Colors::BLUE),
                    Modification::AddTypes(Types::ARTIFACT),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::Then]),
        Wording::of(2).refers(&[(0, Reference::It)]),
    ])
    .grants(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
