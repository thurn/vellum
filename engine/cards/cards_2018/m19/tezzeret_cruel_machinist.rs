// Generated from the card store by `just card header`: notes go below the end marker.
//! Tezzeret, Cruel Machinist {4}{U}{U}
//! Legendary Planeswalker — Tezzeret, loyalty 4
//!
//! +1: Draw a card.
//! 0: Until your next turn, target artifact you control becomes a 5/5 creature in addition to its
//! other types.
//! −7: Put any number of cards from your hand onto the battlefield face down. They're 5/5 artifact
//! creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TezzeretCruelMachinist
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&draw(you(), 1)),
        Ability::activated(Cost::loyalty(0))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                    Modification::AddTypes(Types::CREATURE),
                ],
                Duration::UntilYourNextTurn,
            )),
        Ability::activated(Cost::loyalty(-7)).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Any),
                Prompt::new(Purpose::Look)
                    .any_number()
                    .places(Place::Battlefield, Place::None),
            ),
            Effect::put_face_down_as_artifacts(those()),
        ])),
    ])
    .card();
