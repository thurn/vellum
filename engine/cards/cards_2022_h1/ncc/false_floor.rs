// Generated from the card store by `just card header`: notes go below the end marker.
//! False Floor {4}
//! Artifact
//!
//! This artifact enters tapped.
//! Creatures enter tapped.
//! {2}, {T}, Exile this artifact: Exile all untapped creatures. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread b1a30e7e8add, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FalseFloor
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::enter_tapped(&Filter::Types(Types::CREATURE))),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .effect(&exile(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Tapped),
        ])))),
    ])
    .card();
