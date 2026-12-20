// Generated from the card store by `just card header`: notes go below the end marker.
//! Nucklavee {4}{U/R}{U/R}
//! Creature — Beast, 4/4
//!
//! When this creature enters, you may return target red sorcery card from your graveyard to your
//! hand.
//! When this creature enters, you may return target blue instant card from your graveyard to your
//! hand.
// End of the generated card header.
// Phase draft 3d1a5dfb9436: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nucklavee
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::SORCERY),
                    Filter::Whose(&Players::You),
                    Filter::Colors(Colors::RED),
                ]),
            ))
            .effect(&may(you(), &return_to_hand(target()))),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::INSTANT),
                    Filter::Whose(&Players::You),
                    Filter::Colors(Colors::BLUE),
                ]),
            ))
            .effect(&may(you(), &return_to_hand(target()))),
    ])
    .card();
