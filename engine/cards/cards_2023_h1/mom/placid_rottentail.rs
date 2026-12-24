// Generated from the card store by `just card header`: notes go below the end marker.
//! Placid Rottentail {G}
//! Creature — Fungus Rabbit, 1/1
//!
//! Vigilance
//! {2}{G}, Exile this card from your graveyard: Put two +1/+1 counters on target creature. Activate
//! only as a sorcery.
// End of the generated card header.
// Provisional (unread 2135c7c03a67, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlacidRottentail
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{G}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .as_a_sorcery()
    .in_graveyard()
    .target(&TargetSpec::creature())
    .effect(&add_counters(target(), CounterKind::PlusOne, 2))])
    .card();
