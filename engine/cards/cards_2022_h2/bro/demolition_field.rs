// Generated from the card store by `just card header`: notes go below the end marker.
//! Demolition Field
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}, Sacrifice this land: Destroy target nonbasic land an opponent controls. That land's
//! controller may search their library for a basic land card, put it onto the battlefield, then
//! shuffle. You may search your library for a basic land card, put it onto the battlefield, then
//! shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC: Filter = Filter::All(&[land(), Filter::Supertypes(Supertypes::BASIC)]);

pub static CARD: CardDef = Printed::DemolitionField
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::permanent(Filter::All(&[
                land(),
                Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&sequence(&[
                destroy(target()),
                may(
                    its_controller(),
                    &search(its_controller(), BASIC, Found::OntoBattlefield),
                ),
                may(you(), &search(you(), BASIC, Found::OntoBattlefield)),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
