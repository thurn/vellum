// Generated from the card store by `just card header`: notes go below the end marker.
//! Waterspout Djinn {2}{U}{U}
//! Creature — Djinn, 4/4
//!
//! Flying
//! At the beginning of your upkeep, sacrifice this creature unless you return an untapped Island
//! you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 4e917f66fbc4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaterspoutDjinn
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_choose(
                you(),
                permanents(Filter::All(&[
                    Filter::All(&[
                        Filter::Subtype(Subtype::Island),
                        Filter::Whose(&Players::You),
                    ]),
                    Filter::Not(&Filter::Tapped),
                ])),
                Prompt::new(Purpose::ReturnToHandCost)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
            if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
