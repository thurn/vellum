// Generated from the card store by `just card header`: notes go below the end marker.
//! Kolaghan, the Storm's Fury {3}{B}{R}
//! Legendary Creature — Dragon, 4/5
//!
//! Flying
//! Whenever a Dragon you control attacks, creatures you control get +1/+0 until end of turn.
//! Dash {3}{B}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Phase draft 0ce714d317c9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::KolaghanTheStormsFury
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::dash(),
    ])
    .casting(&[CastingOption::Dash(mana("{3}{B}{R}"))])
    .card();
