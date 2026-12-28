// Generated from the card store by `just card header`: notes go below the end marker.
//! Return to the Sewers {3}{U}
//! Instant
//!
//! Target creature's owner puts it on their choice of the top or bottom of their library. You
//! create a Mutagen token. (It's an artifact with "{1}, {T}, Sacrifice this token: Put a +1/+1
//! counter on target creature. Activate only as a sorcery.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MUTAGEN;

pub static CARD: CardDef = Printed::ReturnToTheSewers
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            put_into_library(target(), LibraryPosition::TopOrBottom),
            create_tokens(you(), &MUTAGEN, 1),
        ]))])
    .wordings(&[Wording::of(0).says_you().refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&MUTAGEN]);
