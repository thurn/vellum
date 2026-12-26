// Generated from the card store by `just card header`: notes go below the end marker.
//! Field of Ruin
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}, Sacrifice this land: Destroy target nonbasic land an opponent controls. Each player
//! searches their library for a basic land card, puts it onto the battlefield, then shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::FieldOfRuin
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&sequence(&[
                destroy(target()),
                search(
                    Players::EachPlayer,
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                    Found::OntoBattlefield,
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
