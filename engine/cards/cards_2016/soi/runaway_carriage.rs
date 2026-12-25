// Generated from the card store by `just card header`: notes go below the end marker.
//! Runaway Carriage {4}
//! Artifact Creature — Construct, 5/6
//!
//! Trample
//! When this creature attacks or blocks, sacrifice it at end of combat.
// End of the generated card header.
// Provisional (unread 4e325e42a69e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = delay(2);

pub static CARD: CardDef = Printed::RunawayCarriage
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&sacrifice(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
