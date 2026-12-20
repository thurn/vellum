// Generated from the card store by `just card header`: notes go below the end marker.
//! Hana Kami {G}
//! Creature — Spirit, 1/1
//!
//! {1}{G}, Sacrifice this creature: Return target Arcane card from your graveyard to your hand.
// End of the generated card header.
// Phase draft 98973e41b10c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HanaKami
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Subtype(Subtype::Arcane),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
