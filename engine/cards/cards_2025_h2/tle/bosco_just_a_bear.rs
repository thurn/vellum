// Generated from the card store by `just card header`: notes go below the end marker.
//! Bosco, Just a Bear {4}{G}
//! Legendary Creature — Bear, 4/4
//!
//! When Bosco enters, create a Food token for each legendary creature you control. (It's an
//! artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
//! {2}{G}, Sacrifice a Food: Put two +1/+1 counters on Bosco. He gains trample until end of turn.
// End of the generated card header.
// Provisional (unread 5fe7c22d1468, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::BoscoJustABear
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &FOOD,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]))),
            Arrival::NONE,
        )),
        Ability::activated(Cost::of(
            mana("{2}{G}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Food))],
        ))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 2),
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card()
    .creating(&[&FOOD]);
