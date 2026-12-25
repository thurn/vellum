// Generated from the card store by `just card header`: notes go below the end marker.
//! Saprazzan Outrigger {3}{U}
//! Creature — Merfolk, 5/5
//!
//! When this creature attacks or blocks, put it on top of its owner's library at end of combat.
// End of the generated card header.
// Provisional (unread 79bbb9c8882d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = delay(2);

pub static CARD: CardDef = Printed::SaprazzanOutrigger
    .abilities(&[
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&put_into_library(this(), LibraryPosition::Top)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
