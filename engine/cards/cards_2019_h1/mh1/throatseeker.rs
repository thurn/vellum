// Generated from the card store by `just card header`: notes go below the end marker.
//! Throatseeker {2}{B}
//! Creature — Vampire Ninja, 3/2
//!
//! Unblocked attacking Ninjas you control have lifelink.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Throatseeker
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Unblocked,
            Filter::Attacking,
            Filter::Subtype(Subtype::Ninja),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
    })])
    .card();
