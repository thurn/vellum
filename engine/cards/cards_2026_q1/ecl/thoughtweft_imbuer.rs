// Generated from the card store by `just card header`: notes go below the end marker.
//! Thoughtweft Imbuer {3}{W}
//! Creature — Kithkin Advisor, 0/5
//!
//! Whenever a creature you control attacks alone, it gets +X/+X until end of turn, where X is the
//! number of Kithkin you control.
// End of the generated card header.
// Phase draft 871facd67514: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::attacks_alone(
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
    Players::You,
);

pub static CARD: CardDef = Printed::ThoughtweftImbuer
    .abilities(&[Ability::triggered(&TRIGGER_0).where_x().effect(&modify(
        that_card(),
        &[Modification::plus_pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Kithkin),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Kithkin),
                Filter::Whose(&Players::You),
            ]))),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
