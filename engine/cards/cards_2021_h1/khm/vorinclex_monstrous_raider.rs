// Generated from the card store by `just card header`: notes go below the end marker.
//! Vorinclex, Monstrous Raider {4}{G}{G}
//! Legendary Creature — Phyrexian Praetor, 6/6
//!
//! Trample, haste
//! If you would put one or more counters on a permanent or player, put twice that many of each of
//! those kinds of counters on that permanent or player instead.
//! If an opponent would put one or more counters on a permanent or player, they put half that many
//! of each of those kinds of counters on that permanent or player instead, rounded down.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DOUBLED: Replacement =
    Replacement::counters_you_put(&Filter::Any, Players::EachPlayer, Rewrite::Multiply(2));
static HALVED: Replacement = Replacement::counters_put_by(
    Players::EachOpponent,
    &Filter::Any,
    Players::EachPlayer,
    Rewrite::HalveRoundedDown,
);

pub static CARD: CardDef = Printed::VorinclexMonstrousRaider
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
    .abilities(&[Ability::replacing(&DOUBLED), Ability::replacing(&HALVED)])
    .card();
