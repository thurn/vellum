// Generated from the card store by `just card header`: notes go below the end marker.
//! Honor-Worn Shaku {3}
//! Artifact
//!
//! {T}: Add {C}.
//! Tap an untapped legendary permanent you control: Untap this artifact.
// End of the generated card header.
// Provisional (unread b44801b9a73c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::HonorWornShaku
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        )]))
        .effect(&Effect::Untap(this())),
    ])
    .card();
