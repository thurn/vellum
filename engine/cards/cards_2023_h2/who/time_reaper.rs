// Generated from the card store by `just card header`: notes go below the end marker.
//! Time Reaper {3}{B}{B}
//! Creature — Alien Horror, 4/4
//!
//! Flying, haste
//! Consume Anomaly — Whenever this creature deals combat damage to a player, put target face-up
//! card they own in exile on the bottom of their library. If you do, you gain 3 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target face-up card they own in exile".
const THEIR_EXILED: Filter = Filter::All(&[
    Filter::Owned(&Players::ThatPlayer),
    Filter::Not(&Filter::FaceDown),
]);

pub static CARD: CardDef = Printed::TimeReaper
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::one(TargetKind::ExiledCard, THEIR_EXILED))
            .effect(&sequence(&[
                put_into_library(target(), LibraryPosition::Bottom),
                if_then(Condition::Did, &gain_life(you(), 3)),
            ])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Consume Anomaly")])
    .card();
