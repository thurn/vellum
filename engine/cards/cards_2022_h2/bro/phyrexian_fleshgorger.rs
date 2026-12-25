// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Fleshgorger {7}
//! Artifact Creature — Phyrexian Wurm, 7/5
//!
//! Prototype {1}{B}{B} — 3/3 (You may cast this spell with different mana cost, color, and size. It
//! keeps its abilities and types.)
//! Menace, lifelink
//! Ward—Pay life equal to this creature's power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FACE: Face = Printed::PhyrexianFleshgorger
    .keywords(Keywords::LIFELINK.union(Keywords::MENACE))
    .abilities(&[Ability::ward(Cost::part(&CostPart::LifeFor(
        &Amount::Power(this()),
    )))]);

pub static CARD: CardDef = card(Card::PhyrexianFleshgorger, &[FACE, FACE.prototyped()]);
