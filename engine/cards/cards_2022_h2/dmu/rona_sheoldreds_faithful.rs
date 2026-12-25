// Generated from the card store by `just card header`: notes go below the end marker.
//! Rona, Sheoldred's Faithful {1}{U}{B}{B}
//! Legendary Creature — Human Wizard, 3/4
//!
//! Whenever you cast an instant or sorcery spell, each opponent loses 1 life.
//! You may cast this card from your graveyard by discarding two cards in addition to paying its
//! other costs.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RonaSheoldredsFaithful
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .effect(&lose_life(each_opponent(), 1)),
    ])
    .casting(&[CastingOption::FromGraveyard {
        only_if: None,
        parts: &[CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                filter: Filter::Any,
                other: false,
                measure: Measure::Count(2),
            },
        )],
        enters_with: None,
    }])
    .card();
