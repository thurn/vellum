// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos Ickspitter {1}{B}{R}
//! Creature — Thrull, 1/1
//!
//! {T}: This creature deals 1 damage to target creature and that creature's controller loses 1
//! life.
// End of the generated card header.
// Provisional (unread 55f4cafdd22b, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakdosIckspitter
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
            lose_life(controller_of(target()), 1),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
