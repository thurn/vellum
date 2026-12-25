// Generated from the card store by `just card header`: notes go below the end marker.
//! Stoic Ephemera {2}{W}
//! Creature — Spirit, 5/5
//!
//! Defender (This creature can't attack.)
//! Flying
//! When this creature blocks, sacrifice it at end of combat.
// End of the generated card header.
// Provisional (unread 9a02c5713a66, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoicEphemera
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::BLOCKS).effect(&delay(1)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&sacrifice(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
