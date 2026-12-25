// Generated from the card store by `just card header`: notes go below the end marker.
//! Galvanic Giant {3}{U}
//! Creature — Giant Wizard, 3/3
//!
//! Whenever you cast a spell with mana value 5 or greater, tap target creature an opponent controls
//! and put a stun counter on it.
//!
//! Storm Reading {5}{U}{U}
//! Instant — Adventure
//!
//! Draw four cards, then discard two cards. (Then exile this card. You may cast the creature later
//! from exile.)
// End of the generated card header.
// Provisional (unread 1e512619299d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::GalvanicGiant,
    PrintedShape::GalvanicGiant,
    &[
        Printed::GalvanicGiant
            .abilities(&[Ability::triggered(
                &const { Trigger::casts(Players::You, mana_value_at_least(5)) },
            )
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
            ]))])
            .wordings(&[Wording::of(0).joined(&[Join::And])]),
        Printed::StormReading
            .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 4), discard(you(), 2)]))])
            .wordings(&[Wording::of(0).joined(&[Join::Then])]),
    ],
);
