// Generated from the card store by `just card header`: notes go below the end marker.
//! Airdrop Aeronauts {3}{W}{W}
//! Creature — Dwarf Scout, 4/3
//!
//! Flying
//! Revolt — When this creature enters, if a permanent left the battlefield under your control this
//! turn, you gain 5 life.
// End of the generated card header.
// Provisional (unread 373451a1e72d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AirdropAeronauts
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .revolt()
        .effect(&gain_life(you(), 5))])
    .card();
