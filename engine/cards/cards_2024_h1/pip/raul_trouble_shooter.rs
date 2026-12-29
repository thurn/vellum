// Generated from the card store by `just card header`: notes go below the end marker.
//! Raul, Trouble Shooter {1}{U}{B}
//! Legendary Creature — Zombie Mutant Rogue, 1/4
//!
//! Once during each of your turns, you may cast a spell from among cards in your graveyard that
//! were milled this turn.
//! {T}: Each player mills a card. (They each put the top card of their library into their
//! graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Cards in your graveyard that were milled this turn."
static MILLED: EachTurnAmong = EachTurnAmong {
    spells: Filter::Any,
    cards: Filter::GraveArrival(GraveArrival::Milled),
};

pub static CARD: CardDef = Printed::RaulTroubleShooter
    .abilities(&[
        Ability::cast_from_graveyard_each_turn_among(&MILLED),
        Ability::activated(Cost::TAP).effect(&mill(each_player(), 1)),
    ])
    .card();
