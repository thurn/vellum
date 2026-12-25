// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeant Vampire {4}{B}{B}
//! Creature — Vampire, 4/4
//!
//! Lifelink
//! When this creature dies, destroy target creature an opponent controls and you gain 4 life.
// End of the generated card header.
// Provisional (unread 032982e58457, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VengeantVampire
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 4)]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
