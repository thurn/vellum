// Generated from the card store by `just card header`: notes go below the end marker.
//! Shao Jun {1}{U}{R}
//! Legendary Creature — Human Assassin, 3/3
//!
//! Leap Strike — During your turn, Shao Jun has flying and first strike.
//! Rope Dart — Tap two untapped artifacts you control: Shao Jun deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (unread 071fc53874a9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::ShaoJun
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(
                Keywords::FLYING.union(Keywords::FIRST_STRIKE),
            )],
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
        .effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Leap Strike"),
        FlavorWord::new(1, "Rope Dart"),
    ])
    .card();
