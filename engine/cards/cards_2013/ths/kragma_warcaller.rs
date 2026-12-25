// Generated from the card store by `just card header`: notes go below the end marker.
//! Kragma Warcaller {3}{B}{R}
//! Creature — Minotaur Warrior, 2/3
//!
//! Minotaur creatures you control have haste.
//! Whenever a Minotaur you control attacks, it gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 03ca1e94d80c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Minotaur),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::KragmaWarcaller
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Minotaur),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&modify(
            that_card(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
