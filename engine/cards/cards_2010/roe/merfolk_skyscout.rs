// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Skyscout {2}{U}{U}
//! Creature — Merfolk Scout, 2/3
//!
//! Flying
//! Whenever this creature attacks or blocks, untap target permanent.
// End of the generated card header.
// Provisional (unread 44af92bd6a96, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = Effect::Untap(target());

pub static CARD: CardDef = Printed::MerfolkSkyscout
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
