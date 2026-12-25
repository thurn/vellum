// Generated from the card store by `just card header`: notes go below the end marker.
//! Dune Diviner {2}{G}
//! Creature — Snake Cleric, 2/3
//!
//! {1}, Tap an untapped Desert you control: You gain 1 life.
// End of the generated card header.
// Provisional (unread 0cb97ace819b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::DuneDiviner
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Desert),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        )],
    ))
    .effect(&gain_life(you(), 1))])
    .card();
