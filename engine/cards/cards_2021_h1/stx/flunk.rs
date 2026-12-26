// Generated from the card store by `just card header`: notes go below the end marker.
//! Flunk {1}{B}
//! Instant
//!
//! Target creature gets -X/-X until end of turn, where X is 7 minus the number of cards in that
//! creature's controller's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HAND: Amount = Amount::Count(&hand_of(&Players::ControllerOf(target())));
const SHRINK: Amount = Amount::Difference(&Amount::Fixed(7), &HAND);

pub static CARD: CardDef = Printed::Flunk
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::minus_pt_by(&SHRINK, &SHRINK)],
            Duration::EndOfTurn,
        ))])
    .card();
