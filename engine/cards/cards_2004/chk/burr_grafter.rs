// Generated from the card store by `just card header`: notes go below the end marker.
//! Burr Grafter {3}{G}
//! Creature — Spirit, 2/2
//!
//! Sacrifice this creature: Target creature gets +2/+2 until end of turn.
//! Soulshift 3 (When this creature dies, you may return target Spirit card with mana value 3 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Phase draft c812e323fbb4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurrGrafter
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
        Ability::soulshift(3),
    ])
    .card();
