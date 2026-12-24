// Generated from the card store by `just card header`: notes go below the end marker.
//! Tajuru Warcaller {3}{G}{G}
//! Creature — Elf Warrior Ally, 2/1
//!
//! Rally — Whenever this creature or another Ally you control enters, creatures you control get
//! +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 504cdbdb3740, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TajuruWarcaller
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Rally")])
    .card();
