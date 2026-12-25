// Generated from the card store by `just card header`: notes go below the end marker.
//! Cradle Clearcutter {6}
//! Artifact Creature — Golem, 3/6
//!
//! Prototype {2}{G} — 1/3 (You may cast this spell with different mana cost, color, and size. It
//! keeps its abilities and types.)
//! {T}: Add an amount of {G} equal to this creature's power.
// End of the generated card header.
// Provisional (unread aef3f123f22c, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ABILITIES: &[Ability] = &[Ability::mana_of(
    Cost::TAP,
    &[Term::counted(
        ManaColor::Green,
        Amount::Power(Objects::This),
    )],
)];
const FACE: Face = Printed::CradleClearcutter.abilities(ABILITIES);

pub static CARD: CardDef = card(Card::CradleClearcutter, &[FACE, FACE.prototyped()]);
