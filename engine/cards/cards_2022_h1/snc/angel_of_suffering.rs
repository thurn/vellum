// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of Suffering {3}{B}{B}
//! Creature — Nightmare Angel, 5/3
//!
//! Flying
//! If damage would be dealt to you, prevent that damage and mill twice that many cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DamageMatch, Recipients};

static TO_YOU: DamageMatch = DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Players(Players::You)),
    combat: None,
};

pub static CARD: CardDef = Printed::AngelOfSuffering
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(
        &Replacement::prevents_damage_to_mill_times(&TO_YOU, Players::You, 2),
    )])
    .card();
