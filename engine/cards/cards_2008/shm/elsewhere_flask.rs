// Generated from the card store by `just card header`: notes go below the end marker.
//! Elsewhere Flask {2}
//! Artifact
//!
//! When this artifact enters, draw a card.
//! Sacrifice this artifact: Choose a basic land type. Each land you control becomes that type until
//! end of turn.
// End of the generated card header.
// Provisional (unread 945842625d1b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElsewhereFlask
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&sequence(&[
            choose_value(you(), ChosenKind::BasicLandType),
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::Chosen {
                    kind: ChosenKind::BasicLandType,
                    set: true,
                }],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();
