// Generated from the card store by `just card header`: notes go below the end marker.
//! Tuinvale Treefolk {5}{G}
//! Creature — Treefolk Druid, 6/5
//!
//! Oaken Boon {3}{G}
//! Sorcery — Adventure
//!
//! Put two +1/+1 counters on target creature. (Then exile this card. You may cast the creature
//! later from exile.)
// End of the generated card header.
// Phase draft a6ffc4556913: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TuinvaleTreefolk,
    PrintedShape::TuinvaleTreefolk,
    &[
        Printed::TuinvaleTreefolk,
        Printed::OakenBoon.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 2))]),
    ],
);
