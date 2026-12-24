// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlewand Oak {2}{G}
//! Creature — Treefolk Warrior, 1/3
//!
//! Whenever a Forest you control enters, this creature gets +2/+2 until end of turn.
//! Whenever you cast a Treefolk spell, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 20965245e8ab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Forest),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BattlewandOak
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Subtype(Subtype::Treefolk),
        ))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
