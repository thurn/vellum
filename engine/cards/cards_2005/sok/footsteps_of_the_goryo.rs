// Generated from the card store by `just card header`: notes go below the end marker.
//! Footsteps of the Goryo {2}{B}
//! Sorcery — Arcane
//!
//! Return target creature card from your graveyard to the battlefield. Sacrifice that creature at
//! the beginning of the next end step.
// End of the generated card header.
// Provisional (unread 0b2bef4d8f22, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FootstepsOfTheGoryo
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
