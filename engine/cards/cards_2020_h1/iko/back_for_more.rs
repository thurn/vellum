// Generated from the card store by `just card header`: notes go below the end marker.
//! Back for More {4}{B}{G}
//! Instant
//!
//! Return target creature card from your graveyard to the battlefield. When you do, it fights up to
//! one target creature you don't control. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BackForMore
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                reflexive_carrying_objects(Condition::Did, 1, &those()),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Not(&yours())]),
            ))
            .effect(&fight(Objects::Carried, target())),
    ])
    .card();
