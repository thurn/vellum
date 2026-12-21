// Generated from the card store by `just card header`: notes go below the end marker.
//! Thoughtweft Lieutenant {G}{W}
//! Creature — Kithkin Soldier, 2/2
//!
//! Whenever this creature or another Kithkin you control enters, target creature you control gets
//! +1/+1 and gains trample until end of turn.
// End of the generated card header.
// Phase draft 6cc901bf78a9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Kithkin),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ThoughtweftLieutenant
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
