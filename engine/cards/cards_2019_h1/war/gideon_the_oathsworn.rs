// Generated from the card store by `just card header`: notes go below the end marker.
//! Gideon, the Oathsworn {4}{W}{W}
//! Legendary Planeswalker — Gideon, loyalty 4
//!
//! Whenever you attack with two or more non-Gideon creatures, put a +1/+1 counter on each of those
//! creatures.
//! +2: Until end of turn, Gideon becomes a 5/5 white Soldier creature that's still a planeswalker.
//! Prevent all damage that would be dealt to him this turn. (He can't attack if he was cast this
//! turn.)
//! −9: Exile Gideon and each creature your opponents control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GideonTheOathsworn
    .abilities(&[
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Gideon)),
            ]),
            Declared::at_least(2),
        ))
        .effect(&add_counters(Objects::Carried, CounterKind::PlusOne, 1)),
        Ability::activated(Cost::loyalty(2)).effect(&sequence(&[
            modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                    Modification::SetColors(Colors::WHITE),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::SetSubtype(Subtype::Soldier),
                ],
                Duration::EndOfTurn,
            ),
            prevent_damage(
                Recipients::Permanents(this()),
                Prevention::All,
                None,
                PreventSide::To,
                false,
            ),
        ])),
        Ability::activated(Cost::loyalty(-9)).effect(&exile(Objects::And(
            &this(),
            &permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ))),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
