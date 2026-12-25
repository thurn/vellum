// Generated from the card store by `just card header`: notes go below the end marker.
//! Pillardrop Warden {3}{R}
//! Creature — Spirit Dwarf, 1/5
//!
//! Reach
//! {2}, {T}, Sacrifice this creature: Return target instant or sorcery card from your graveyard to
//! your hand. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread c5f05367bea1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PillardropWarden
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
