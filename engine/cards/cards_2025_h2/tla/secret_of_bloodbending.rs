// Generated from the card store by `just card header`: notes go below the end marker.
//! Secret of Bloodbending {U}{U}{U}{U}
//! Sorcery — Lesson
//!
//! As an additional cost to cast this spell, you may waterbend {10}.
//! You control target opponent during their next combat phase. If this spell's additional cost was
//! paid, you control that player during their next turn instead. (You see all cards that player
//! could see and make all decisions for them.)
//! Exile Secret of Bloodbending.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SecretOfBloodbending
    .casting(&[CastingOption::Additional {
        cost: ManaCost::generic(10),
        parts: &[CostPart::waterbend(10)],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            if_else(
                Condition::Paid(CastingKind::Additional),
                &control_player(target_player()),
                &control_player_in_combat(target_player()),
            ),
            exile(this()),
        ]))])
    .card();
