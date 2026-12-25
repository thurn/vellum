// Generated from the card store by `just card header`: notes go below the end marker.
//! Keeper of the Nine Gales {2}{U}
//! Creature — Bird Wizard, 1/2
//!
//! Flying
//! {T}, Tap two untapped Birds you control: Return target permanent to its owner's hand.
// End of the generated card header.
// Provisional (unread 2b6181f375b5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::KeeperOfTheNineGales
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Bird),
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
