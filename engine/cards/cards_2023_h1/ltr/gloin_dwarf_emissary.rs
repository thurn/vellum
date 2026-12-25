// Generated from the card store by `just card header`: notes go below the end marker.
//! Glóin, Dwarf Emissary {2}{R}
//! Legendary Creature — Dwarf Advisor, 3/3
//!
//! Whenever you cast a historic spell, create a Treasure token. This ability triggers only once
//! each turn. (Artifacts, legendaries, and Sagas are historic.)
//! {T}, Sacrifice a Treasure: Goad target creature. (Until your next turn, that creature attacks
//! each combat if able and attacks a player other than you if able.)
// End of the generated card header.
// Provisional (unread b8490a29ba3a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::GloinDwarfEmissary
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Historic))
            .triggers_once_each_turn()
            .effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Subtype(Subtype::Treasure)),
        ]))
        .target(&TargetSpec::creature())
        .effect(&goad(target())),
    ])
    .card()
    .creating(&[&TREASURE]);
