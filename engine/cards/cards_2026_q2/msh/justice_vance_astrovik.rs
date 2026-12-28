// Generated from the card store by `just card header`: notes go below the end marker.
//! Justice, Vance Astrovik {2}{U}
//! Legendary Creature — Mutant Hero, 2/2
//!
//! Flying
//! When Justice enters, return up to one target nonland, nontoken permanent to its owner's hand.
//! Whenever another nonland permanent you control is returned to its owner's hand, put a +1/+1
//! counter on Justice.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Another nonland permanent you control is returned to its owner's hand".
const ANOTHER_RETURNED: Trigger = Trigger::of(
    vellum_card::TriggerEvent::ReturnedToHand,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Not(&Filter::Types(Types::LAND)),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::JusticeVanceAstrovik
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Not(&Filter::Token),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::triggered(&ANOTHER_RETURNED).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
