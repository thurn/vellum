// Generated from the card store by `just card header`: notes go below the end marker.
//! Krosan Wayfarer {G}
//! Creature — Human Druid, 1/1
//!
//! Sacrifice this creature: You may put a land card from your hand onto the battlefield.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrosanWayfarer
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&sequence(&[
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
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ])),
    ])
    .card();
