// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrion Imp {3}{B}
//! Creature — Imp, 2/3
//!
//! Flying
//! When this creature enters, you may exile target creature card from a graveyard. If you do, you
//! gain 2 life.
// End of the generated card header.
// Phase draft 22218771aa06: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarrionImp
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            may(you(), &exile(target())),
            if_then(Condition::Did, &gain_life(you(), 2)),
        ]))])
    .card();
