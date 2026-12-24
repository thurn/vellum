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
// Provisional (unread a6ffc4556913, rulings, ui): `just set debt` says what is left to settle.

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
