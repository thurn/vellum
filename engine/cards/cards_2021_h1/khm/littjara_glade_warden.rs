// Generated from the card store by `just card header`: notes go below the end marker.
//! Littjara Glade-Warden {3}{G}
//! Creature — Shapeshifter, 3/3
//!
//! Changeling (This card is every creature type.)
//! {2}{G}, {T}, Exile a creature card from your graveyard: Put two +1/+1 counters on target
//! creature. Activate only as a sorcery.
// End of the generated card header.
// Phase draft 30d1f71a8374: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LittjaraGladeWarden
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{G}"),
        &[
            CostPart::TAP,
            CostPart::exile(1, Zone::Graveyard, Filter::Types(Types::CREATURE)),
        ],
    ))
    .as_a_sorcery()
    .target(&TargetSpec::creature())
    .effect(&add_counters(target(), CounterKind::PlusOne, 2))])
    .card();
