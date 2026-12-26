// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Juggler {2}{R}
//! Creature — Goblin Shaman, 2/2
//!
//! Whenever this creature becomes blocked, clash with an opponent. If you win, this creature deals
//! 4 damage to each creature blocking it. (Each clashing player reveals the top card of their
//! library, then puts that card on their choice of the top or bottom. A player wins if their card
//! had a greater mana value.)
// End of the generated card header.
// Provisional (unread b16baeda6237, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireJuggler
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&sequence(&[
            clash_with_an_opponent(),
            if_then(
                if_you_win_the_clash(),
                &Effect::DealDamage {
                    to: Recipients::Permanents(permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::InCombatWith(CombatSide::Blocking, &this()),
                    ]))),
                    amount: Amount::Fixed(4),
                },
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card();
