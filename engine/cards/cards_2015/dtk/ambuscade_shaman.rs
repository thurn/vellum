// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambuscade Shaman {2}{B}
//! Creature — Orc Shaman, 2/2
//!
//! Whenever this creature or another creature you control enters, that creature gets +2/+2 until
//! end of turn.
//! Dash {3}{B} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Phase draft 056bd21a09f2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AmbuscadeShaman
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&modify(
            that_card(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
        Ability::dash(),
    ])
    .casting(&[CastingOption::Dash(mana("{3}{B}"))])
    .card();
