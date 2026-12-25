// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Junk {2}
//! Artifact Creature — Wall, 0/7
//!
//! Defender (This creature can't attack.)
//! When this creature blocks, return it to its owner's hand at end of combat. (Return it only if
//! it's on the battlefield.)
// End of the generated card header.
// Provisional (unread 5de7740e8e09, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfJunk
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::BLOCKS).effect(&delay(1)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&return_to_hand(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
