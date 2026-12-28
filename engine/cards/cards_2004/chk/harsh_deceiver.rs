// Generated from the card store by `just card header`: notes go below the end marker.
//! Harsh Deceiver {3}{W}
//! Creature — Spirit, 1/4
//!
//! {1}: Look at the top card of your library.
//! {2}: Reveal the top card of your library. If it's a land card, untap this creature and it gets
//! +1/+1 until end of turn. Activate only once each turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarshDeceiver
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}")))
            .effect(&look_at(you(), top_of_library(&you(), 1))),
        Ability::activated(Cost::mana(mana("{2}")))
            .once_each_turn()
            .effect(&sequence(&[
                reveal(top_of_library(&you(), 1)),
                if_then(
                    Condition::Is(those(), Filter::Types(Types::LAND)),
                    &sequence(&[
                        Effect::Untap(this()),
                        modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
                    ]),
                ),
            ])),
    ])
    .card();
