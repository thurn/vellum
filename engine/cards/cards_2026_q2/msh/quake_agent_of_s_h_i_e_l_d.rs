// Generated from the card store by `just card header`: notes go below the end marker.
//! Quake, Agent of S.H.I.E.L.D. {2}{W}
//! Legendary Creature — Inhuman Spy Hero, 3/3
//!
//! Seismic Takedown — Whenever you cast a noncreature spell, tap target creature or land.
// End of the generated card header.
// Provisional (unread 02a954d176b9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuakeAgentOfSHIELD
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
            ))
            .effect(&Effect::Tap(target())),
    ])
    .flavor_words(&[FlavorWord::new(0, "Seismic Takedown")])
    .card();
