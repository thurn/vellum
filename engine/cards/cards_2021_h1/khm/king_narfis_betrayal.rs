// Generated from the card store by `just card header`: notes go below the end marker.
//! King Narfi's Betrayal {1}{U}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Each player mills four cards. Then you may exile a creature or planeswalker card from each
//! graveyard.
//! II, III — Until end of turn, you may cast spells from among cards exiled with this Saga, and you
//! may spend mana as though it were mana of any color to cast those spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TAKEN: Filter = Filter::AnyOf(&[
    Filter::Types(Types::CREATURE),
    Filter::Types(Types::PLANESWALKER),
]);

pub static CARD: CardDef = Printed::KingNarfisBetrayal
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[
            mill(each_player(), 4),
            for_each_player(
                Players::EachPlayer,
                &sequence(&[
                    may_choose(
                        you(),
                        cards_in(Zone::Graveyard, &Players::ThatPlayer, TAKEN),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    exile_linked(those()),
                ]),
            ),
        ])),
        Ability::chapters::<2, 3>().effect(&permit_cast(
            you(),
            exiled_with_this(),
            Duration::EndOfTurn,
            CastTerms::PLAIN.any_color(),
        )),
    ])
    .card();
