// Generated from the card store by `just card header`: notes go below the end marker.
//! Feral Deceiver {3}{G}
//! Creature — Spirit, 3/2
//!
//! {1}: Look at the top card of your library.
//! {2}: Reveal the top card of your library. If it's a land card, this creature gets +2/+2 and
//! gains trample until end of turn. Activate only once each turn.
// End of the generated card header.
// Provisional (unread 3f157eb0f86f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeralDeceiver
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
                            Modification::ModifyPt(2, 2),
                            Modification::AddKeywords(Keywords::TRAMPLE),
                        ],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .card();
