// Generated from the card store by `just card header`: notes go below the end marker.
//! Tradewind Rider {3}{U}
//! Creature — Spirit, 1/4
//!
//! Flying
//! {T}, Tap two untapped creatures you control: Return target permanent to its owner's hand.
// End of the generated card header.
// Provisional (unread 7cd15954d419, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::TradewindRider
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(2),
            },
        ),
    ]))
    .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
    .effect(&return_to_hand(target()))])
    .card();
