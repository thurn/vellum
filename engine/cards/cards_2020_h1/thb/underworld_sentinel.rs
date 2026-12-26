// Generated from the card store by `just card header`: notes go below the end marker.
//! Underworld Sentinel {3}{B}{B}
//! Creature — Skeleton Soldier, 4/5
//!
//! Whenever this creature attacks, exile target creature card from your graveyard.
//! When this creature dies, put all cards exiled with it onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnderworldSentinel
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&exile_linked(target())),
        Ability::triggered(&Trigger::DIES).effect(&put_onto_battlefield(&onto_battlefield_under(
            Objects::ExiledWithThis,
            you(),
        ))),
    ])
    .card();
