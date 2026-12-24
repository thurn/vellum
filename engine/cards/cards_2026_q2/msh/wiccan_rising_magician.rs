// Generated from the card store by `just card header`: notes go below the end marker.
//! Wiccan, Rising Magician {4}{U}
//! Legendary Creature — Mutant Warlock Hero, 4/4
//!
//! Flying
//! Whenever you cast a noncreature spell, exile another target nonland, nontoken permanent. Return
//! that card to the battlefield under its owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread bfd898d38615, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WiccanRisingMagician
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Not(&Filter::Types(Types::LAND)),
                        Filter::Not(&Filter::Token),
                    ]),
                )
                .other(),
            )
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
