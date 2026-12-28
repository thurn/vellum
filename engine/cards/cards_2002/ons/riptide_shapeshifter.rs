// Generated from the card store by `just card header`: notes go below the end marker.
//! Riptide Shapeshifter {3}{U}{U}
//! Creature — Shapeshifter, 3/3
//!
//! {2}{U}{U}, Sacrifice this creature: Choose a creature type. Reveal cards from the top of your
//! library until you reveal a creature card of that type. Put that card onto the battlefield and
//! shuffle the rest into your library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{PutTo, Revealed};

pub static CARD: CardDef = Printed::RiptideShapeshifter
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{U}{U}"), &[CostPart::SACRIFICE])).effect(&sequence(
            &[
                choose_value(you(), ChosenKind::CreatureType),
                reveal_until_then(
                    you(),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Chosen(ChosenKind::CreatureType),
                    ]),
                    &Revealed {
                        found: PutTo::Battlefield { tapped: false },
                        rest: LibraryRest::Shuffled,
                        matches: 1,
                    },
                ),
            ],
        )),
    ])
    .card();
