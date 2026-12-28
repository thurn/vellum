// Generated from the card store by `just card header`: notes go below the end marker.
//! Origin of the Avengers {1}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Scry 2.
//! II — You may put a Hero creature card with mana value 3 or less from your hand onto the
//! battlefield. If you don't, draw a card.
//! III — Put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OriginOfTheAvengers
    .abilities(&[
        Ability::chapter(1).effect(&scry(you(), 2)),
        Ability::chapter(2).effect(&sequence(&[
            sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &you(),
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Subtype(Subtype::Hero),
                            mana_value_at_most(3),
                        ]),
                    ),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ]),
            if_then(Condition::Not(&Condition::Did), &draw(you(), 1)),
        ])),
        Ability::chapter(3).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
