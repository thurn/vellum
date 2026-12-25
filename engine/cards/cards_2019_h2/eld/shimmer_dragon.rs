// Generated from the card store by `just card header`: notes go below the end marker.
//! Shimmer Dragon {4}{U}{U}
//! Creature — Dragon, 5/6
//!
//! Flying
//! As long as you control four or more artifacts, this creature has hexproof. (It can't be the
//! target of spells or abilities your opponents control.)
//! Tap two untapped artifacts you control: Draw a card.
// End of the generated card header.
// Provisional (unread f823c595fd4e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::ShimmerDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(2),
            },
        )]))
        .effect(&draw(you(), 1)),
    ])
    .card();
