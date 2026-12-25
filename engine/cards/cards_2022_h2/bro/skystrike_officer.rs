// Generated from the card store by `just card header`: notes go below the end marker.
//! Skystrike Officer {2}{U}
//! Creature — Human Soldier, 2/3
//!
//! Flying
//! Whenever this creature attacks, create a 1/1 colorless Soldier artifact creature token.
//! Tap three untapped Soldiers you control: Draw a card.
// End of the generated card header.
// Provisional (unread f3fec59e1cf5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Skystrike Officer
use vellum_card::cost::{Chosen, Measure};
static SOLDIER: CardDef = Token::SoldierTokenC.card();

pub static CARD: CardDef = Printed::SkystrikeOfficer
    .keywords(Keywords::FLYING)
    .abilities(&[
        whenever_attacks(&create_tokens(you(), &SOLDIER, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Soldier),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(3),
            },
        )]))
        .effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&SOLDIER]);
