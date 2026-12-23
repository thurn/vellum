// Generated from the card store by `just card header`: notes go below the end marker.
//! Greenwarden of Murasa {4}{G}{G}
//! Creature — Elemental, 5/4
//!
//! When this creature enters, you may return target card from your graveyard to your hand.
//! When this creature dies, you may exile it. If you do, return target card from your graveyard to
//! your hand.
// End of the generated card header.
// Phase draft 13f5a09d45cf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreenwardenOfMurasa
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::You),
            ))
            .effect(&may(you(), &return_to_hand(target()))),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::You),
            ))
            .effect(&sequence(&[
                may(you(), &exile(Objects::TriggeredOnIn(Zone::Graveyard))),
                if_then(Condition::Did, &return_to_hand(target())),
            ])),
    ])
    .card();
