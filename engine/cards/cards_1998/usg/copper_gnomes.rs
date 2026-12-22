// Generated from the card store by `just card header`: notes go below the end marker.
//! Copper Gnomes {2}
//! Artifact Creature — Gnome, 1/1
//!
//! {4}, Sacrifice this creature: You may put an artifact card from your hand onto the battlefield.
// End of the generated card header.
// Phase draft de5b7b3817af: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CopperGnomes
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::SACRIFICE])).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::ARTIFACT)),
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
        ])),
    ])
    .card();
