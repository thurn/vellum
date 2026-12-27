// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Command {3}{G}{G}
//! Sorcery
//!
//! Choose two —
//! • Target player gains 7 life.
//! • Put target noncreature permanent on top of its owner's library.
//! • Target player shuffles their graveyard into their library.
//! • Search your library for a creature card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimalCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(&gain_life(target_player(), 7), &[TargetSpec::player()]),
            Mode::new(
                &put_into_library(target(), LibraryPosition::Top),
                &[TargetSpec::permanent(Filter::Not(&creature()))],
            ),
            Mode::new(
                &shuffle_into(target_player(), graveyard_of(&target_player())),
                &[TargetSpec::player()],
            ),
            Mode::new(
                &search(you(), Filter::Types(Types::CREATURE), Found::RevealToHand),
                &[],
            ),
        ],
    ))])
    .card();
