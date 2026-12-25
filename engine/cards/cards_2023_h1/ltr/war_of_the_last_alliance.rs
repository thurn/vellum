// Generated from the card store by `just card header`: notes go below the end marker.
//! War of the Last Alliance {3}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Search your library for a legendary creature card, reveal it, put it into your hand,
//! then shuffle.
//! III — Creatures you control gain double strike until end of turn. The Ring tempts you.
// End of the generated card header.
// Provisional (unread 2d99618cffcf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarOfTheLastAlliance
    .abilities(&[
        Ability::chapters::<1, 2>().effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]),
            Found::RevealToHand,
        )),
        Ability::chapter(3).effect(&sequence(&[
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            ),
            ring_tempts(you()),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);
