// Generated from the card store by `just card header`: notes go below the end marker.
//! Brutal Deceiver {2}{R}
//! Creature — Spirit, 2/2
//!
//! {1}: Look at the top card of your library.
//! {2}: Reveal the top card of your library. If it's a land card, this creature gets +1/+0 and
//! gains first strike until end of turn. Activate only once each turn.
// End of the generated card header.
// Provisional (unread a899533047e8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrutalDeceiver
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}")))
            .effect(&look_at(you(), top_of_library(&you(), 1))),
        Ability::activated(Cost::mana(mana("{2}")))
            .once_each_turn()
            .effect(&sequence(&[
                reveal(top_of_library(&you(), 1)),
                if_then(
                    Condition::Is(those(), Filter::Types(Types::LAND)),
                    &modify(
                        this(),
                        &[
                            Modification::ModifyPt(1, 0),
                            Modification::AddKeywords(Keywords::FIRST_STRIKE),
                        ],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .card();
