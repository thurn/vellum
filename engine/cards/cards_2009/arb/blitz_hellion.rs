// Generated from the card store by `just card header`: notes go below the end marker.
//! Blitz Hellion {3}{R}{G}
//! Creature — Hellion, 7/7
//!
//! Trample, haste
//! At the beginning of the end step, this creature's owner shuffles it into their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlitzHellion
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&shuffle_into(Players::OwnerOf(this()), this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
