// Generated from the card store by `just card header`: notes go below the end marker.
//! Didgeridoo {1}
//! Artifact
//!
//! {3}: You may put a Minotaur permanent card from your hand onto the battlefield.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Didgeridoo
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}"))).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Subtype(Subtype::Minotaur),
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
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ])),
    ])
    .card();
