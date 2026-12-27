// Generated from the card store by `just card header`: notes go below the end marker.
//! Fathom Seer {1}{U}
//! Creature — Illusion, 1/3
//!
//! Morph—Return two Islands you control to their owner's hand. (You may cast this card face down as
//! a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
//! When this creature is turned face up, draw two cards.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Return two Islands you control to their owner's hand".
static TWO_ISLANDS: CostPart = CostPart::Chosen(
    CostAction::ReturnToHand,
    Chosen {
        zone: Zone::Battlefield,
        filter: Filter::All(&[Filter::Subtype(Subtype::Island), yours()]),
        other: false,
        measure: Measure::Count(2),
    },
);

pub static CARD: CardDef = Printed::FathomSeer
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&draw(you(), 2))])
    .casting(&[CastingOption::Morph(Cost::part(&TWO_ISLANDS))])
    .card();
