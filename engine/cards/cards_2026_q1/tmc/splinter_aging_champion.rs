// Generated from the card store by `just card header`: notes go below the end marker.
//! Splinter, Aging Champion {2}{W}
//! Legendary Creature — Mutant Ninja Rat, 2/2
//!
//! When Splinter enters, destroy up to one target tapped creature.
//! When Splinter leaves the battlefield, you and another target player each draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SplinterAgingChampion
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            ))
            .effect(&destroy(target())),
        Ability::triggered(&Trigger::LEAVES)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[draw(you(), 1), draw(target_player(), 1)])),
    ])
    .card();
