// Generated from the card store by `just card header`: notes go below the end marker.
//! Propagator Drone {1}{G}
//! Creature — Eldrazi Drone, 2/2
//!
//! Devoid (This card has no color.)
//! Creature tokens you control have evolve. (They have "Whenever a creature you control enters, if
//! it has greater power or toughness than this token, put a +1/+1 counter on this token." They see
//! this creature enter.)
//! {3}{G}: Create a 0/1 colorless Eldrazi Spawn creature token with "Sacrifice this token: Add
//! {C}."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

pub static CARD: CardDef = Printed::PropagatorDrone
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                creature(),
                Filter::Token,
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated(Cost::of(mana("{3}{G}"), &[])).effect(&create_tokens(
            you(),
            &ELDRAZI_SPAWN,
            1,
        )),
    ])
    .grants(&[Ability::evolve()])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
