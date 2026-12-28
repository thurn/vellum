// Generated from the card store by `just card header`: notes go below the end marker.
//! Obeka, Brute Chronologist {1}{U}{B}{R}
//! Legendary Creature — Ogre Wizard, 3/4
//!
//! {T}: The player whose turn it is may end the turn. (Exile all spells and abilities from the
//! stack. The player whose turn it is discards down to their maximum hand size. Damage wears off,
//! and "this turn" and "until end of turn" effects end.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The player whose turn it is".
const TURN_PLAYER: Players = Players::Who(&Players::EachPlayer, &Condition::TurnOf(Players::You));

pub static CARD: CardDef = Printed::ObekaBruteChronologist
    .abilities(&[Ability::activated(Cost::TAP).effect(&may(TURN_PLAYER, &end_turn()))])
    .card();
