// Generated from the card store by `just card header`: notes go below the end marker.
//! Radiant, Serra Archangel {6}{W}
//! Legendary Creature — Angel, 6/4
//!
//! Flying
//! Tap another untapped creature you control with flying: Radiant gains protection from the color
//! of your choice until end of turn.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (unread 30cc9e3e7af1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::RadiantSerraArchangel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Keywords(Keywords::FLYING),
                ]),
                other: true,
                measure: Measure::Count(1),
            },
        )]))
        .effect(&modify(
            this(),
            &[Modification::AddProtection(Protection::ChosenColor)],
            Duration::EndOfTurn,
        )),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();
