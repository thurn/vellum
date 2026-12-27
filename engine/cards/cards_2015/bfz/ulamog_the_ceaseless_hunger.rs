// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulamog, the Ceaseless Hunger {10}
//! Legendary Creature — Eldrazi, 10/10
//!
//! When you cast this spell, exile two target permanents.
//! Indestructible
//! Whenever Ulamog attacks, defending player exiles the top twenty cards of their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UlamogTheCeaselessHunger
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .target(&TargetSpec::exactly(2, TargetKind::Permanent, Filter::Any))
            .effect(&exile(target())),
        whenever_attacks(&exile(top_of_library(&defending_player(), 20))),
    ])
    .wordings(&[Wording::of(0).before_keywords()])
    .card();
