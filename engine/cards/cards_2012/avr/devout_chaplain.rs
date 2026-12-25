// Generated from the card store by `just card header`: notes go below the end marker.
//! Devout Chaplain {2}{W}
//! Creature — Human Cleric, 2/2
//!
//! {T}, Tap two untapped Humans you control: Exile target artifact or enchantment.
// End of the generated card header.
// Provisional (unread 6254079b9622, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::DevoutChaplain
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Human),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(2),
            },
        ),
    ]))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::ENCHANTMENT),
        ]),
    ))
    .effect(&exile(target()))])
    .card();
