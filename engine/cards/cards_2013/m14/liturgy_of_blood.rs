// Generated from the card store by `just card header`: notes go below the end marker.
//! Liturgy of Blood {3}{B}{B}
//! Sorcery
//!
//! Destroy target creature. Add {B}{B}{B}.
// End of the generated card header.
// Phase draft 16edcd841c58: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LiturgyOfBlood
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            add_mana_of_kind(you(), ManaColor::Black, Amount::Fixed(3)),
        ]))])
    .card();
