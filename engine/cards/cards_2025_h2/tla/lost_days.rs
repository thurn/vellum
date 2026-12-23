// Generated from the card store by `just card header`: notes go below the end marker.
//! Lost Days {4}{U}
//! Instant — Lesson
//!
//! The owner of target creature or enchantment puts it into their library second from the top or on
//! the bottom. You create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

pub static CARD: CardDef = Printed::LostDays
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(
            Types::CREATURE.union(Types::ENCHANTMENT),
        )))
        .effect(&sequence(&[
            put_into_library(target(), LibraryPosition::FromTopOrBottom(2)),
            create_tokens(you(), &CLUE, 1),
        ]))])
    .card()
    .creating(&[&CLUE]);
