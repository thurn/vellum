// Generated from the card store by `just card header`: notes go below the end marker.
//! Monstrous Vortex {3}{G}
//! Enchantment
//!
//! Whenever you cast a creature spell with power 5 or greater, discover X, where X is that spell's
//! mana value. (Exile cards from the top of your library until you exile a nonland card with that
//! mana value or less. Cast it without paying its mana cost or put it into your hand. Put the rest
//! on the bottom in a random order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// X is the mana value of the spell whose casting triggered the ability.
const X: Amount = Amount::ManaValue(Objects::TriggeredOn);
const DISCOVER: Effect = discover!(X);

pub static CARD: CardDef = Printed::MonstrousVortex
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::All(&[creature(), power_at_least(5)]),
    ))
    .effect(&DISCOVER)])
    .card();
