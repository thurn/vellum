// Generated from the card store by `just card header`: notes go below the end marker.
//! Return to Action {1}{B}
//! Instant
//!
//! Until end of turn, target creature gets +1/+0 and gains lifelink and "When this creature dies,
//! return it to the battlefield tapped under its owner's control."
// End of the generated card header.
// Provisional (unread 7564a74334f3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::ReturnToAction
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::LIFELINK),
                Modification::grant(0),
            ],
            Duration::EndOfTurn,
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .grants(&[
        Ability::triggered(&Trigger::DIES).effect(&put_onto_battlefield(&PutOnto {
            objects: Objects::TriggeredOnIn(Zone::Graveyard),
            under: None,
            tapped: true,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        })),
    ])
    .card();
