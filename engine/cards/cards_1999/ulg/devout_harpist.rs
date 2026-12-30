// Generated from the card store by `just card header`: notes go below the end marker.
//! Devout Harpist {W}
//! Creature — Human, 1/1
//!
//! {T}: Destroy target Aura attached to a creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature", as the Aura's host.
const CREATURES: Objects = permanents(creature());

pub static CARD: CardDef = Printed::DevoutHarpist
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Subtype(Subtype::Aura),
            Filter::AttachedTo(&CREATURES),
        ])))
        .effect(&destroy(target()))])
    .card();
