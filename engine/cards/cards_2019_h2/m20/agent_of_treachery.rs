// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent of Treachery {5}{U}{U}
//! Creature — Human Rogue, 2/3
//!
//! When this creature enters, gain control of target permanent.
//! At the beginning of your end step, if you control three or more permanents you don't own, draw
//! three cards.
// End of the generated card header.
// Provisional (unread 2063f32b1a33, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgentOfTreachery
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::Indefinite,
            )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Not(&Filter::Owned(&Players::You)),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&draw(you(), 3)),
    ])
    .card();
