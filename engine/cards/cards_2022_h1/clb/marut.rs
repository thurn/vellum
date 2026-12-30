// Generated from the card store by `just card header`: notes go below the end marker.
//! Marut {8}
//! Artifact Creature — Construct, 7/7
//!
//! Trample
//! When this creature enters, if mana from a Treasure was spent to cast it, create a Treasure token
//! for each mana from a Treasure spent to cast it. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread a59347011c9d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::Marut
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Paid(PaidAmount::ManaSpentFrom {
                objects: Objects::This,
                from: Subtype::Treasure,
            }),
            Comparison::MoreThan,
            Amount::Fixed(0),
        ))
        .effect(&create_tokens_arriving(
            you(),
            &TREASURE,
            Amount::Paid(PaidAmount::ManaSpentFrom {
                objects: Objects::This,
                from: Subtype::Treasure,
            }),
            Arrival::NONE,
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card()
    .creating(&[&TREASURE]);
