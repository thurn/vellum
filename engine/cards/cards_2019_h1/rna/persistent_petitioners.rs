// Generated from the card store by `just card header`: notes go below the end marker.
//! Persistent Petitioners {1}{U}
//! Creature — Human Advisor, 1/3
//!
//! {1}, {T}: Target player mills a card. (They put the top card of their library into their
//! graveyard.)
//! Tap four untapped Advisors you control: Target player mills twelve cards.
//! A deck can have any number of cards named Persistent Petitioners.
// End of the generated card header.
// Provisional (unread c62a3dd5a437, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::PersistentPetitioners
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 1)),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Advisor),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(4),
            },
        )]))
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 12)),
        Ability::ANY_NUMBER_IN_DECK,
    ])
    .card();
