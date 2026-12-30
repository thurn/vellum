// Generated from the card store by `just card header`: notes go below the end marker.
//! Bone Mask {4}
//! Artifact
//!
//! {2}, {T}: The next time a source of your choice would deal damage to you this turn, prevent that
//! damage. Exile cards from the top of your library equal to the damage prevented this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoneMask
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .effect(&prevent_next_from_chosen_source_then(1)),
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&exile_prevented_from_library()),
    ])
    .card();
