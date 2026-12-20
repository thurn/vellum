// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Overseer {2}{R}{R}{R}
//! Creature — Beast, 4/4
//!
//! {R}{R}: Target creature gets +1/-1 until end of turn.
// End of the generated card header.
// Phase draft 3f96b9a4d347: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneOverseer
    .abilities(&[Ability::activated(Cost::mana(mana("{R}{R}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        ))])
    .card();
