// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrion Beetles {B}
//! Creature — Insect, 1/1
//!
//! {2}{B}, {T}: Exile up to three target cards from a single graveyard.
// End of the generated card header.
// Provisional (unread 24833b8ede3a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarrionBeetles
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::up_to(3, TargetKind::GraveyardCard, Filter::Any).same_owner())
            .effect(&exile(target())),
    ])
    .card();
