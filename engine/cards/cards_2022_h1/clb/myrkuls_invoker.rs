// Generated from the card store by `just card header`: notes go below the end marker.
//! Myrkul's Invoker {2}{B}
//! Creature — Cat Rogue, 2/3
//!
//! Psychic Blades — {8}: Creatures you control get +2/+0 and gain menace until end of turn. (A
//! creature with menace can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (unread 6e53c7acd5d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyrkulsInvoker
    .abilities(
        &[Ability::activated(Cost::mana(mana("{8}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
            Duration::EndOfTurn,
        ))],
    )
    .flavor_words(&[FlavorWord::new(0, "Psychic Blades")])
    .card();
