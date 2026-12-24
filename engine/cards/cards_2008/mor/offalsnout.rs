// Generated from the card store by `just card header`: notes go below the end marker.
//! Offalsnout {2}{B}
//! Creature — Elemental, 2/2
//!
//! Flash
//! When this creature leaves the battlefield, exile target card from a graveyard.
//! Evoke {B} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (unread 8638c5f9b688, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Offalsnout
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::LEAVES)
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&exile(target())),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{B}"),
        parts: &[],
    }])
    .card();
