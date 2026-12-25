// Generated from the card store by `just card header`: notes go below the end marker.
//! The Antiquities War {3}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Look at the top five cards of your library. You may reveal an artifact card from among
//! them and put it into your hand. Put the rest on the bottom of your library in a random order.
//! III — Artifacts you control become artifact creatures with base power and toughness 5/5 until
//! end of turn.
// End of the generated card header.
// Provisional (unread 533ce89abe49, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheAntiquitiesWar
    .abilities(&[
        Ability::chapters::<1, 2>().effect(&dig(
            you(),
            5,
            Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::ARTIFACT))),
            LibraryOrder::Random,
        )),
        Ability::chapter(3).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
