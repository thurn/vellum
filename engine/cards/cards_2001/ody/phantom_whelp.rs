// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantom Whelp {1}{U}
//! Creature — Illusion Dog, 2/2
//!
//! When this creature attacks or blocks, return it to its owner's hand at end of combat. (Return it
//! only if it's on the battlefield.)
// End of the generated card header.
// Provisional (unread 878e15546208, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = delay(2);

pub static CARD: CardDef = Printed::PhantomWhelp
    .abilities(&[
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&return_to_hand(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
