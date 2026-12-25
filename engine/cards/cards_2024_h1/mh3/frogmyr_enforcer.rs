// Generated from the card store by `just card header`: notes go below the end marker.
//! Frogmyr Enforcer {7}
//! Artifact Creature — Frog Myr, 4/4
//!
//! Prototype {3}{R} — 2/2 (You may cast this spell with different mana cost, color, and size. It
//! keeps its abilities and types.)
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ABILITIES: &[Ability] = &[Ability::affinity(&AFFINITY_FOR_ARTIFACTS)];

const ENFORCER: Face = Printed::FrogmyrEnforcer.abilities(ABILITIES);

pub static CARD: CardDef = card(Card::FrogmyrEnforcer, &[ENFORCER, ENFORCER.prototyped()]);
