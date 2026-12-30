// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of the Forgotten {6}{W}{W}
//! Creature — Cat Beast, 6/6
//!
//! Flying
//! When this creature enters, if you cast it, return any number of target permanent cards with
//! cycling abilities from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeraldOfTheForgotten
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Cast(Objects::This))
        .target(&TargetSpec::up_to(
            u8::MAX,
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::HasCycling,
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&return_to_battlefield(target()))])
    .card();
