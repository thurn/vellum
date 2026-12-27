// Generated from the card store by `just card header`: notes go below the end marker.
//! Gilt-Leaf Archdruid {3}{G}{G}
//! Creature — Elf Druid, 3/3
//!
//! Whenever you cast a Druid spell, you may draw a card.
//! Tap seven untapped Druids you control: Gain control of all lands target player controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::GiltLeafArchdruid
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Subtype(Subtype::Druid),
        ))
        .effect(&may(you(), &draw(you(), 1))),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Druid),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(7),
            },
        )]))
        .target(&TargetSpec::player())
        .effect(&modify(
            permanents_controlled_by(&target_player(), Filter::Types(Types::LAND)),
            &[Modification::Control],
            Duration::Indefinite,
        )),
    ])
    .card();
