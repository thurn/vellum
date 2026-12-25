// Generated from the card store by `just card header`: notes go below the end marker.
//! Cinder Wall {R}
//! Creature — Wall, 3/3
//!
//! Defender
//! When this creature blocks, destroy it at end of combat.
// End of the generated card header.
// Provisional (unread f33df05285e9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CinderWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::BLOCKS).effect(&delay(1)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
