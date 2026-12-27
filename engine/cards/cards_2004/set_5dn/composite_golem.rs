// Generated from the card store by `just card header`: notes go below the end marker.
//! Composite Golem {6}
//! Artifact Creature — Golem, 4/4
//!
//! Sacrifice this creature: Add {W}{U}{B}{R}{G}.
// End of the generated card header.
// Provisional (unread da52906a5c5c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CompositeGolem
    .abilities(&[Ability::mana_of(
        Cost::of_parts(&[CostPart::SACRIFICE]),
        &[
            Term::one(ManaColor::White),
            Term::one(ManaColor::Blue),
            Term::one(ManaColor::Black),
            Term::one(ManaColor::Red),
            Term::one(ManaColor::Green),
        ],
    )])
    .card();
