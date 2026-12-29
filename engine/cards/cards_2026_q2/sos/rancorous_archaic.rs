// Generated from the card store by `just card header`: notes go below the end marker.
//! Rancorous Archaic {5}
//! Creature — Avatar, 2/2
//!
//! Reach, trample
//! Converge — This creature enters with a +1/+1 counter on it for each color of mana spent to cast
//! it.
// End of the generated card header.
// Provisional (unread 374abb36f27b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RancorousArchaic
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::ColorsSpent,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();
