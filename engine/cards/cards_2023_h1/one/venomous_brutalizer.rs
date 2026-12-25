// Generated from the card store by `just card header`: notes go below the end marker.
//! Venomous Brutalizer {2}{G}{G}
//! Creature — Phyrexian Knight, 4/4
//!
//! Toxic 3 (Players dealt combat damage by this creature also get three poison counters.)
//! When this creature enters, you may pay {1}{G}. If you do, proliferate. (Choose any number of
//! permanents and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread 6625027b6cb8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VenomousBrutalizer
    .abilities(&[
        Ability::toxic(3),
        when_enters(&sequence(&[
            may_pay(you(), mana("{1}{G}")),
            if_then(if_you_do(), &Effect::Proliferate),
        ])),
    ])
    .card();
