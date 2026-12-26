// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadows' Verdict {3}{B}{B}
//! Sorcery
//!
//! Exile all creatures and planeswalkers with mana value 3 or less from the battlefield and all
//! creature and planeswalker cards with mana value 3 or less from all graveyards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creature and planeswalker ... with mana value 3 or less".
const SMALL: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
    mana_value_at_most(3),
]);

pub static CARD: CardDef = Printed::ShadowsVerdict
    .abilities(&[Ability::spell().effect(&exile(Objects::And(
        &permanents(SMALL),
        &cards_in(Zone::Graveyard, &Players::EachPlayer, SMALL),
    )))])
    .card();
