// Generated from the card store by `just card header`: notes go below the end marker.
//! Thousand-Year Storm {4}{U}{R}
//! Enchantment
//!
//! Whenever you cast an instant or sorcery spell, copy it for each other instant and sorcery spell
//! you've cast before it this turn. You may choose new targets for the copies.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CAST: Trigger = Trigger::casts(Players::You, instant_or_sorcery());

pub static CARD: CardDef = Printed::ThousandYearStorm
    .abilities(&[Ability::triggered(&CAST).effect(&copy_spell_times(
        Objects::TriggeredOn,
        Amount::YourInstantsAndSorceriesCastBefore,
    ))])
    .card();
