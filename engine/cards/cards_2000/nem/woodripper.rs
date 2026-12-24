// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodripper {3}{G}{G}
//! Creature — Beast, 4/6
//!
//! Fading 3 (This creature enters with three fade counters on it. At the beginning of your upkeep,
//! remove a fade counter from it. If you can't, sacrifice it.)
//! {1}, Remove a fade counter from this creature: Destroy target artifact.
// End of the generated card header.
// Provisional (unread 0e9c1970aff3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Woodripper
    .abilities(&[
        Ability::fading(3),
        Ability::fading_upkeep(),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::remove(CounterKind::Fade)],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target())),
    ])
    .card();
