// Generated from the card store by `just card header`: notes go below the end marker.
//! Voja, Jaws of the Conclave {2}{R}{G}{W}
//! Legendary Creature — Wolf, 5/5
//!
//! Vigilance, trample, ward {3}
//! Whenever Voja attacks, put X +1/+1 counters on each creature you control, where X is the number
//! of Elves you control. Draw a card for each Wolf you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VojaJawsOfTheConclave
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::ward(Cost::mana(mana("{3}"))),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&sequence(&[
                Effect::AddCounters {
                    objects: permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    kind: CounterKind::PlusOne,
                    count: Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Elf),
                        Filter::Whose(&Players::You),
                    ]))),
                },
                Effect::Draw {
                    player: you(),
                    count: Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Wolf),
                        Filter::Whose(&Players::You),
                    ]))),
                },
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .card();
