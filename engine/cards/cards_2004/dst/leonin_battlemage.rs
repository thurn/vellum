// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonin Battlemage {3}{W}
//! Creature — Cat Wizard, 2/3
//!
//! {T}: Target creature gets +1/+1 until end of turn.
//! Whenever you cast a spell, you may untap this creature.
// End of the generated card header.
// Phase draft 3fd42584ab95: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeoninBattlemage
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .effect(&may(you(), &Effect::Untap(this()))),
    ])
    .card();
