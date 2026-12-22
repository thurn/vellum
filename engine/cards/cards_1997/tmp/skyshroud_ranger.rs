// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyshroud Ranger {G}
//! Creature — Elf Ranger, 1/1
//!
//! {T}: You may put a land card from your hand onto the battlefield. Activate only as a sorcery.
// End of the generated card header.
// Phase draft 51d4a0c0d61c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyshroudRanger
    .abilities(&[Ability::activated(Cost::TAP)
        .as_a_sorcery()
        .effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: None,
            }),
        ]))])
    .card();
