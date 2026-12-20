// Generated from the card store by `just card header`: notes go below the end marker.
//! Pile On {3}{B}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Destroy target creature or planeswalker. Surveil 2. (Look at the top two cards of your library,
//! then put any number of them into your graveyard and the rest on top of your library in any
//! order.)
// End of the generated card header.
// Phase draft 657c9de37e64: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PileOn
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), surveil(you(), 2)]))])
    .card();
