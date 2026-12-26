// Generated from the card store by `just card header`: notes go below the end marker.
//! Embalmer's Tools {2}
//! Artifact
//!
//! Activated abilities of creature cards in your graveyard cost {1} less to activate.
//! Tap an untapped Zombie you control: Target player mills a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::EmbalmersTools
    .abilities(&[
        Ability::rule_change(&RuleChange::ability_costs(
            Players::EachPlayer,
            AbilityCost {
                sources: AbilitySources::GraveyardMatching(&Filter::Types(Types::CREATURE)),
                mana_abilities: true,
                less: 1,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Any,
                targeting: None,
            },
        )),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Zombie),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        )]))
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 1)),
    ])
    .card();
