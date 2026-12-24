// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyshooter {1}{G}
//! Creature — Centaur Archer, 1/2
//!
//! Reach (This creature can block creatures with flying.)
//! {T}, Sacrifice this creature: Destroy target attacking or blocking creature with flying.
// End of the generated card header.
// Provisional (unread d1f34956c684, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Skyshooter
    .keywords(Keywords::REACH)
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
