// Generated from the card store by `just card header`: notes go below the end marker.
//! Gitaxian Anatomist {3}{U}
//! Creature — Phyrexian Wizard, 2/5
//!
//! When this creature enters, you may tap it. If you do, proliferate. (Choose any number of
//! permanents and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread 79ffca8110c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GitaxianAnatomist
    .abilities(&[when_enters(&sequence(&[
        may(you(), &Effect::Tap(this())),
        if_then(Condition::Did, &Effect::Proliferate),
    ]))])
    .card();
