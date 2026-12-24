// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightfoot Technique {1}{W}
//! Instant
//!
//! Put a +1/+1 counter on target creature. It gains flying and indestructible until end of turn.
//! (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread 8a79231a4bca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightfootTechnique
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::FLYING.union(Keywords::INDESTRUCTIBLE),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
