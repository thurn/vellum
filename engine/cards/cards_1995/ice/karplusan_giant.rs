// Generated from the card store by `just card header`: notes go below the end marker.
//! Karplusan Giant {6}{R}
//! Creature — Giant, 3/3
//!
//! Tap an untapped snow land you control: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 7aac7f7269d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::KarplusanGiant
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::SNOW),
            ]),
            other: false,
            measure: Measure::Count(1),
        },
    )]))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
