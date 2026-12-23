// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Whorl {2}{B}
//! Sorcery
//!
//! Target opponent discards two cards. Then if you control a Rat, surveil 2. (Look at the top two
//! cards of your library, then put any number of them into your graveyard and the rest on top of
//! your library in any order.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychicWhorl
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            discard(target_player(), 2),
            if_then(
                exists(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Rat),
                    yours(),
                ]))),
                &surveil(you(), 2),
            ),
        ]))])
    .card();
