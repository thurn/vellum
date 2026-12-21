// Generated from the card store by `just card header`: notes go below the end marker.
//! Turntimber Ranger {3}{G}{G}
//! Creature — Elf Scout Ranger Ally, 2/2
//!
//! Whenever this creature or another Ally you control enters, you may create a 2/2 green Wolf
//! creature token. If you do, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft a5d4210975b4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Turntimber Ranger
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);
static WOLF: CardDef = Token::WolfToken.card();

pub static CARD: CardDef = Printed::TurntimberRanger
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may(you(), &create_tokens(you(), &WOLF, 1)),
        if_then(
            Condition::Did,
            &add_counters(this(), CounterKind::PlusOne, 1),
        ),
    ]))])
    .card()
    .creating(&[&WOLF]);
