// Generated from the card store by `just card header`: notes go below the end marker.
//! Basking Rootwalla {G}
//! Creature — Lizard, 1/1
//!
//! {1}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
//! Madness {0} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Phase draft 4d53c3d43cf8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BaskingRootwalla
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{G}")))
            .once_each_turn()
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(ManaCost::NONE)])
    .card();
