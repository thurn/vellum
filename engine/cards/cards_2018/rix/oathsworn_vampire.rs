// Generated from the card store by `just card header`: notes go below the end marker.
//! Oathsworn Vampire {1}{B}
//! Creature — Vampire Knight, 2/2
//!
//! This creature enters tapped.
//! You may cast this card from your graveyard if you gained life this turn.
// End of the generated card header.
// Provisional (unread 0cdba148c24a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OathswornVampire
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::cast_self_from(Zone::Graveyard).only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])
    .card();
