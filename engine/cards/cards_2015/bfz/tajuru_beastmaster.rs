// Generated from the card store by `just card header`: notes go below the end marker.
//! Tajuru Beastmaster {5}{G}
//! Creature — Elf Warrior Ally, 5/5
//!
//! Rally — Whenever this creature or another Ally you control enters, creatures you control get
//! +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 2685eee7fe00, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TajuruBeastmaster
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Rally")])
    .card();
