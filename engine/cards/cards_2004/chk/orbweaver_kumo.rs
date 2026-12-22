// Generated from the card store by `just card header`: notes go below the end marker.
//! Orbweaver Kumo {4}{G}{G}
//! Creature — Spirit, 3/4
//!
//! Reach (This creature can block creatures with flying.)
//! Whenever you cast a Spirit or Arcane spell, this creature gains forestwalk until end of turn.
//! (It can't be blocked as long as defending player controls a Forest.)
// End of the generated card header.
// Phase draft 03d9c9d45d8f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrbweaverKumo
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .effect(&modify(
        this(),
        &[Modification::AddKeywords(Keywords::FORESTWALK)],
        Duration::EndOfTurn,
    ))])
    .card();
