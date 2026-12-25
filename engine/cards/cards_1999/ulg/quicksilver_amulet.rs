// Generated from the card store by `just card header`: notes go below the end marker.
//! Quicksilver Amulet {4}
//! Artifact
//!
//! {4}, {T}: You may put a creature card from your hand onto the battlefield.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuicksilverAmulet
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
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
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ])),
    ])
    .card();
