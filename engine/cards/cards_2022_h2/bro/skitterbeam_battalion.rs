// Generated from the card store by `just card header`: notes go below the end marker.
//! Skitterbeam Battalion {9}
//! Artifact Creature — Construct, 4/4
//!
//! Prototype {3}{R}{R} — 2/2 (You may cast this spell with different mana cost, color, and size. It
//! keeps its abilities and types.)
//! Trample, haste
//! When this creature enters, if you cast it, create two tokens that are copies of it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ABILITIES: &[Ability] = &[Ability::triggered(&Trigger::ENTERS)
    .only_if(&Condition::Cast(Objects::This))
    .effect(&create_copies_arriving(
        you(),
        this(),
        Amount::Fixed(2),
        None,
        &Arrival::NONE,
    ))];
const FACE: Face = Printed::SkitterbeamBattalion
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(ABILITIES)
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])]);

pub static CARD: CardDef = card(Card::SkitterbeamBattalion, &[FACE, FACE.prototyped()]);
