// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidden Herbalists {1}{G}
//! Creature — Human Druid, 2/2
//!
//! Revolt — When this creature enters, if a permanent left the battlefield under your control this
//! turn, add {G}{G}.
// End of the generated card header.
// Provisional (unread 609b60b8694f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HiddenHerbalists
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .revolt()
        .effect(&add_mana_of_kind(you(), ManaColor::Green, Amount::Fixed(2)))])
    .card();
