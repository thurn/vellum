// Generated from the card store by `just card header`: notes go below the end marker.
//! Warchanter of Mogis {3}{B}{B}
//! Creature — Minotaur Shaman, 3/3
//!
//! Inspired — Whenever this creature becomes untapped, target creature you control gains intimidate
//! until end of turn. (A creature with intimidate can't be blocked except by artifact creatures
//! and/or creatures that share a color with it.)
// End of the generated card header.
// Provisional (unread 89a75b86e0da, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarchanterOfMogis
    .abilities(&[Ability::triggered(&Trigger::BECOMES_UNTAPPED)
        .inspired()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::INTIMIDATE)],
            Duration::EndOfTurn,
        ))])
    .card();
