// Generated from the card store by `just card header`: notes go below the end marker.
//! Metathran Aerostat {2}{U}{U}
//! Creature — Metathran, 2/2
//!
//! Flying
//! {X}{U}: You may put a creature card with mana value X from your hand onto the battlefield. If
//! you do, return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread caa1481e49b2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MetathranAerostat
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{X}{U}"))).effect(&sequence(&[
            sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &you(),
                        Filter::All(&[Filter::Types(Types::CREATURE), mana_value_is_x()]),
                    ),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ]),
            if_then(Condition::Did, &return_to_hand(this())),
        ])),
    ])
    .card();
