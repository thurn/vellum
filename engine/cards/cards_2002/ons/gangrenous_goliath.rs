// Generated from the card store by `just card header`: notes go below the end marker.
//! Gangrenous Goliath {3}{B}{B}
//! Creature — Zombie Giant, 4/4
//!
//! Tap three untapped Clerics you control: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread aff41f529423, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::GangrenousGoliath
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Subtype(Subtype::Cleric),
                Filter::Whose(&Players::You),
            ]),
            other: false,
            measure: Measure::Count(3),
        },
    )]))
    .in_graveyard()
    .effect(&return_to_hand(this()))])
    .card();
