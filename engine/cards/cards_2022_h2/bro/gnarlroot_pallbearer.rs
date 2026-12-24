// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnarlroot Pallbearer {4}{G}{G}
//! Creature — Treefolk Druid, 5/5
//!
//! Trample
//! When this creature enters, target creature gets +X/+X until end of turn, where X is the number
//! of creature cards in your graveyard.
// End of the generated card header.
// Phase draft cb98d39ba521: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GnarlrootPallbearer
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
