// Generated from the card store by `just card header`: notes go below the end marker.
//! Hylda of the Icy Crown {2}{W}{U}
//! Legendary Creature — Human Warlock, 3/4
//!
//! Whenever you tap an untapped creature an opponent controls, you may pay {1}. When you do, choose
//! one —
//! • Create a 4/4 white and blue Elemental creature token.
//! • Put a +1/+1 counter on each creature you control.
//! • Scry 2, then draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static ELEMENTAL: CardDef = Token::ElementalToken.card();

/// "[A] creature an opponent controls."
const THEIR_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::HyldaOfTheIcyCrown
    .abilities(&[
        Ability::triggered(&const { Trigger::taps(Players::You, Subject::A(THEIR_CREATURE)) })
            .effect(&sequence(&[
                may_pay(you(), mana("{1}")),
                reflexive(Condition::Did, 1),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE).choosing(&Modal::choose_one(&[
            Mode::new(&create_tokens(you(), &ELEMENTAL, 1), &[]),
            Mode::new(
                &add_counters(permanents(creature_you_control()), CounterKind::PlusOne, 1),
                &[],
            ),
            Mode::new(&sequence(&[scry(you(), 2), draw(you(), 1)]), &[]),
        ])),
    ])
    .card()
    .creating(&[&ELEMENTAL]);
