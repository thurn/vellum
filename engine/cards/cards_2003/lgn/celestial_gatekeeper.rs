// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestial Gatekeeper {3}{W}{W}
//! Creature — Bird Cleric, 2/2
//!
//! Flying
//! When this creature dies, exile it, then return up to two target Bird and/or Cleric permanent
//! cards from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CelestialGatekeeper
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Subtype(Subtype::Bird),
                    Filter::Whose(&Players::You),
                ]),
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Subtype(Subtype::Cleric),
                    Filter::Whose(&Players::You),
                ]),
            ]),
        ))
        .effect(&sequence(&[
            exile(Objects::TriggeredOnIn(Zone::Graveyard)),
            return_to_battlefield(target()),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::It)])])
    .card();
