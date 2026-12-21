// Generated from the card store by `just card header`: notes go below the end marker.
//! Blazing Rootwalla {R}
//! Creature — Lizard, 1/1
//!
//! {R}: This creature gets +2/+0 until end of turn. Activate only once each turn.
//! Madness {0} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Phase draft b38f1afb8202: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlazingRootwalla
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}")))
            .once_each_turn()
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            )),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(ManaCost::NONE)])
    .card();
