// Generated from the card store by `just card header`: notes go below the end marker.
//! Tiamat {2}{W}{U}{B}{R}{G}
//! Legendary Creature — Dragon God, 7/7
//!
//! Flying
//! When Tiamat enters, if you cast it, search your library for up to five Dragon cards not named
//! Tiamat that each have different names, reveal them, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Dragon cards not named Tiamat".
static DRAGONS: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Dragon),
    Filter::Not(&Filter::Named("Tiamat")),
]);

pub static CARD: CardDef = Printed::Tiamat
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&Effect::Search {
        player: Players::You,
        filter: DRAGONS,
        count: Amount::Fixed(5),
        found: Found::DifferentNamesRevealToHand,
    })
    .only_if(&Condition::Cast(Objects::This))])
    .card();
