// Generated from the card store by `just card header`: notes go below the end marker.
//! Skirk Drill Sergeant {1}{R}
//! Creature — Goblin, 2/1
//!
//! Whenever this creature or another Goblin dies, you may pay {2}{R}. If you do, reveal the top
//! card of your library. If it's a Goblin permanent card, put it onto the battlefield. Otherwise,
//! put it into your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const GOBLIN_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::ThisOr(Filter::Subtype(Subtype::Goblin)),
);

pub static CARD: CardDef = Printed::SkirkDrillSergeant
    .abilities(&[Ability::triggered(&GOBLIN_DIES).effect(&sequence(&[
        may_pay(you(), mana("{2}{R}")),
        if_then(
            if_you_do(),
            &sequence(&[
                reveal(top_of_library(&you(), 1)),
                if_else(
                    Condition::Is(
                        those(),
                        Filter::All(&[
                            Filter::Subtype(Subtype::Goblin),
                            Filter::Types(Types::PERMANENT),
                        ]),
                    ),
                    &put_onto_battlefield(&onto_battlefield_under(those(), Players::You)),
                    &put_into_graveyard(those()),
                ),
            ]),
        ),
    ]))])
    .card();
