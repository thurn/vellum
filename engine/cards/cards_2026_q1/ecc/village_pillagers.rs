// Generated from the card store by `just card header`: notes go below the end marker.
//! Village Pillagers {3}{R}{R}
//! Creature — Goblin Warrior, 5/5
//!
//! Wither (This deals damage to creatures in the form of -1/-1 counters.)
//! When this creature enters, it deals 1 damage to each creature your opponents control.
//! Whenever a creature an opponent controls with a counter on it dies, you create a tapped Treasure
//! token.
// End of the generated card header.
// Provisional (unread 66e848842327, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
        with_any_counter(),
    ])),
);

pub static CARD: CardDef = Printed::VillagePillagers
    .keywords(Keywords::WITHER)
    .abilities(&[
        when_enters(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]))),
            amount: Amount::Fixed(1),
        }),
        Ability::triggered(&TRIGGER_0).effect(&create_tapped_tokens(you(), &TREASURE, 1)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).says_you().refers(&[(0, Reference::It)]),
    ])
    .card()
    .creating(&[&TREASURE]);
