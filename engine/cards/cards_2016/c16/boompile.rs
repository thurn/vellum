// Generated from the card store by `just card header`: notes go below the end marker.
//! Boompile {4}
//! Artifact
//!
//! {T}: Flip a coin. If you win the flip, destroy all nonland permanents.
// End of the generated card header.
// Provisional (unread 7a7b85d0c59e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Boompile
    .abilities(&[Ability::activated(Cost::TAP).effect(&sequence(&[
        flip_coin(you()),
        if_then(
            if_you_win_the_flip(),
            &destroy(permanents(Filter::Not(&Filter::Types(Types::LAND)))),
        ),
    ]))])
    .card();
