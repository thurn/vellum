// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitsune's Technique {4}{U}{U}
//! Instant
//!
//! Sneak {1}{U} (You may cast this spell for {1}{U} if you also return an unblocked attacker you
//! control to hand during the declare blockers step.)
//! Target opponent mills half their library, rounded up.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KitsunesTechnique
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&Effect::Mill {
            player: target_player(),
            count: Amount::Half {
                of: &Amount::Count(&library_of(&target_player())),
                round_up: true,
            },
        })])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{1}{U}"))])
    .card();
