// Generated from the card store by `just card header`: notes go below the end marker.
//! Marker Beetles {1}{G}{G}
//! Creature — Insect, 2/3
//!
//! When this creature dies, target creature gets +1/+1 until end of turn.
//! {2}, Sacrifice this creature: Draw a card.
// End of the generated card header.
// Phase draft ab688c788d39: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarkerBeetles
    .abilities(&[
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
