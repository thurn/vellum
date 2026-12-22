// Generated from the card store by `just card header`: notes go below the end marker.
//! Firebrand Ranger {1}{R}
//! Creature — Human Soldier Ranger, 2/1
//!
//! {G}, {T}: You may put a basic land card from your hand onto the battlefield.
// End of the generated card header.
// Phase draft f58316dec5c7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirebrandRanger
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP])).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                ),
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
