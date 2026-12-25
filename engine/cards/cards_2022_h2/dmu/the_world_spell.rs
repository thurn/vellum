// Generated from the card store by `just card header`: notes go below the end marker.
//! The World Spell {5}{G}{G}
//! Enchantment — Saga
//!
//! Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw
//! step. Skipped chapters don't trigger. Sacrifice after III.)
//! I, II — Look at the top seven cards of your library. You may reveal a non-Saga permanent card
//! from among them and put it into your hand. Put the rest on the bottom of your library in a
//! random order.
//! III — Put up to two non-Saga permanent cards from your hand onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheWorldSpell
    .keywords(Keywords::READ_AHEAD)
    .abilities(&[
        Ability::chapters::<1, 2>().effect(&dig(
            you(),
            7,
            Taken::Choose(&may_reveal_into_hand(Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Not(&Filter::Subtype(Subtype::Saga)),
            ]))),
            LibraryOrder::Random,
        )),
        Ability::chapter(3).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Not(&Filter::Subtype(Subtype::Saga)),
                    ]),
                ),
                Prompt::new(Purpose::Look)
                    .most(2)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ])),
    ])
    .card();
