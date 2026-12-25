// Generated from the card store by `just card header`: notes go below the end marker.
//! Sally Pride, Lioness Leader {3}{W}{W}
//! Legendary Creature — Cat Mutant Rebel, 2/4
//!
//! When Sally Pride enters, create X 2/2 red Mutant creature tokens, where X is the number of
//! nontoken creatures you control.
//! Whenever Sally Pride attacks, put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (unread 8e545a044667, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sally Pride, Lioness Leader
static MUTANT: CardDef = Token::MutantToken.card();

pub static CARD: CardDef = Printed::SallyPrideLionessLeader
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &MUTANT,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Token),
                    Filter::Whose(&Players::You),
                ]))),
                Arrival::NONE,
            )),
        whenever_attacks(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card()
    .creating(&[&MUTANT]);
