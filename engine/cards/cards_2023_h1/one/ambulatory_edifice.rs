// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambulatory Edifice {2}{B}
//! Artifact Creature — Phyrexian Construct, 3/2
//!
//! When this creature enters, you may pay 2 life. When you do, target creature gets -1/-1 until end
//! of turn.
// End of the generated card header.
// Phase draft 125bc5a0d6c0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmbulatoryEdifice
    .abilities(&[
        when_enters(&sequence(&[
            may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(2)])),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
