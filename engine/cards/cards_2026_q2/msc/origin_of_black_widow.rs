// Generated from the card store by `just card header`: notes go below the end marker.
//! Origin of Black Widow {2}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Each opponent sacrifices a creature of their choice.
//! II — Creatures you control gain deathtouch until end of turn.
//! III — Each opponent loses 1 life for each creature card in their graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OriginOfBlackWidow
    .abilities(&[
        Ability::chapter(1).effect(&sacrifice_chosen(
            each_opponent(),
            Filter::Types(Types::CREATURE),
            1,
        )),
        Ability::chapter(2).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
        Ability::chapter(3).effect(&for_each_player(
            each_opponent(),
            &Effect::LoseLife {
                player: that_player(),
                amount: Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::ThatPlayer,
                    Filter::Types(Types::CREATURE),
                )),
            },
        )),
    ])
    .card();
