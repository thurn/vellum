// Generated from the card store by `just card header`: notes go below the end marker.
//! Lita, Little Orphan Amphibian {1}{W}
//! Legendary Creature — Mutant Ninja Turtle, 2/1
//!
//! Alliance — Whenever another creature you control enters, choose one that hasn't been chosen this
//! turn.
//! • Put a +1/+1 counter on Lita.
//! • Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3
//! life.")
//! • Scry 1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

static UNCHOSEN: Modal = Modal::choose(
    ModeCount::ONE_UNCHOSEN_THIS_TURN,
    &[
        Mode::new(&add_counters(this(), CounterKind::PlusOne, 1), &[]),
        Mode::new(&create_tokens(you(), &FOOD, 1), &[]),
        Mode::new(&scry(you(), 1), &[]),
    ],
);

const ANOTHER_CREATURE_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::LitaLittleOrphanAmphibian
    .abilities(&[Ability::triggered(&ANOTHER_CREATURE_ENTERS).choosing(&UNCHOSEN)])
    .flavor_words(&[FlavorWord::new(0, "Alliance")])
    .card()
    .creating(&[&FOOD]);
