// Generated from the card store by `just card header`: notes go below the end marker.
//! The Cauldron of Eternity {10}{B}{B}
//! Legendary Artifact
//!
//! This spell costs {2} less to cast for each creature card in your graveyard.
//! Whenever a creature you control dies, put it on the bottom of its owner's library.
//! {2}{B}, {T}, Pay 2 life: Return target creature card from your graveyard to the battlefield.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TheCauldronOfEternity
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Times(
                2,
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
            )),
        ))
        .on_the_stack(),
        Ability::triggered(&TRIGGER_0).effect(&put_into_library(
            Objects::TriggeredOnIn(Zone::Graveyard),
            LibraryPosition::Bottom,
        )),
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::TAP, CostPart::Life(2)],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_battlefield(target())),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
