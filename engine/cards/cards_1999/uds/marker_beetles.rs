// Generated from the card store by `just card header`: notes go below the end marker.
//! Marker Beetles {1}{G}{G}
//! Creature — Insect, 2/3
//!
//! When this creature dies, target creature gets +1/+1 until end of turn.
//! {2}, Sacrifice this creature: Draw a card.
// End of the generated card header.
// Provisional (unread ab688c788d39, rulings, ui): `just set debt` says what is left to settle.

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
