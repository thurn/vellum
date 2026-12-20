// Generated from the card store by `just card header`: notes go below the end marker.
//! Rubblebelt Maverick {G}
//! Creature — Human Detective, 1/1
//!
//! When this creature enters, surveil 2. (Look at the top two cards of your library, then put any
//! number of them into your graveyard and the rest on top of your library in any order.)
//! {G}, Exile this card from your graveyard: Put a +1/+1 counter on target creature. Activate only
//! as a sorcery.
// End of the generated card header.
// Phase draft 3b035dff5b5b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RubblebeltMaverick
    .abilities(&[
        when_enters(&surveil(you(), 2)),
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::This(CostAction::Exile)]))
            .as_a_sorcery()
            .in_graveyard()
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
