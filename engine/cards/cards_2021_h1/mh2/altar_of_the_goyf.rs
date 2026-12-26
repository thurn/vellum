// Generated from the card store by `just card header`: notes go below the end marker.
//! Altar of the Goyf {5}
//! Kindred Artifact — Lhurgoyf
//!
//! Whenever a creature you control attacks alone, it gets +X/+X until end of turn, where X is the
//! number of card types among cards in all graveyards.
//! Lhurgoyf creatures you control have trample.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const CARD_TYPES: Amount = Amount::CardTypesAmong(&Objects::All {
    zone: Zone::Graveyard,
    filter: Filter::Any,
});

pub static CARD: CardDef = Printed::AltarOfTheGoyf
    .abilities(&[
        Ability::triggered(
            &const { Trigger::attacks_alone(Subject::A(creature_you_control()), Players::You) },
        )
        .effect(&modify(
            Objects::TriggeredOn,
            &[Modification::plus_pt_by(&CARD_TYPES, &CARD_TYPES)],
            Duration::EndOfTurn,
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Lhurgoyf),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .card();
