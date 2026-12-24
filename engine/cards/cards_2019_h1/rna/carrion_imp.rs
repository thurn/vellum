// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrion Imp {3}{B}
//! Creature — Imp, 2/3
//!
//! Flying
//! When this creature enters, you may exile target creature card from a graveyard. If you do, you
//! gain 2 life.
// End of the generated card header.
// Provisional (unread 22218771aa06, rulings, ui): `just set debt` says what is left to settle.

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
