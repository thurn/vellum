// Generated from the card store by `just card header`: notes go below the end marker.
//! Belbe's Portal {5}
//! Artifact
//!
//! As this artifact enters, choose a creature type.
//! {3}, {T}: You may put a creature card of the chosen type from your hand onto the battlefield.
// End of the generated card header.
// Provisional (unread f84f27ce27ea, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BelbesPortal
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Chosen(ChosenKind::CreatureType),
                    ]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ])),
    ])
    .card();
