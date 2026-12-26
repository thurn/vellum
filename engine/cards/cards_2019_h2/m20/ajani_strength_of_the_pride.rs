// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani, Strength of the Pride {2}{W}{W}
//! Legendary Planeswalker — Ajani, loyalty 5
//!
//! +1: You gain life equal to the number of creatures you control plus the number of planeswalkers
//! you control.
//! −2: Create a 2/2 white Cat Soldier creature token named Ajani's Pridemate with "Whenever you
//! gain life, put a +1/+1 counter on this token."
//! 0: If you have at least 15 life more than your starting life total, exile Ajani and each
//! artifact and creature your opponents control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PRIDEMATE: CardDef = Token::AjanisPridemate
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            Objects::This,
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();

const FIFTEEN_ABOVE_STARTING: Condition = Condition::Compare(
    Amount::Life(Players::You),
    Comparison::AtLeast,
    Amount::Plus(15, &Amount::StartingLife(Players::You)),
);

const THEIRS: Objects = permanents(Filter::All(&[
    Filter::AnyOf(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
    ]),
    Filter::Whose(&Players::EachOpponent),
]));

pub static CARD: CardDef = Printed::AjaniStrengthOfThePride
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Sum(
                &Amount::Count(&permanents(Filter::All(&[creature(), yours()]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    yours(),
                ]))),
            ),
        }),
        Ability::activated(Cost::loyalty(-2)).effect(&create_tokens(you(), &PRIDEMATE, 1)),
        Ability::activated(Cost::loyalty(0)).effect(&if_then(
            FIFTEEN_ABOVE_STARTING,
            &exile(Objects::And(&Objects::This, &THEIRS)),
        )),
    ])
    .card()
    .creating(&[&PRIDEMATE]);
